//! Generator for `oxc_formatter`.
//!
//! Boundary with the handwritten side:
//!
//! - The node lists here decide which fragments of the `fmt` skeleton are EMITTED (comment-printing ownership, parentheses frames)
//!   - they change the shape of the generated code, nothing else
//! - Behavior the skeleton queries per node lives on `FormatWrite` (`write`)
//! - A suppressed node prints its whole span verbatim here (an expression-shaped one through `write_suppressed_expression`);
//!   a node owning its terminator is decided before its own `fmt`, by its container
//!   (`Statement`'s fmt, the class element and directive lists), so its `;` follows `semi`
//!
//! Add a new list only for a variation the emitted shape must express;
//! for anything a node merely answers, add a trait method with a total default.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use crate::{
    Codegen, Generator,
    generators::define_generator,
    output::Output,
    schema::{Def, EnumDef, Schema, StructDef, StructOrEnum, TypeDef, TypeId},
};

use super::ast_nodes::formatter_output_path;

/// Nodes whose generated `fmt` prints none of their comments (no leading or trailing pass),
/// because their own `write` or a parent places them at a position the generic passes can't express.
const AST_NODE_WITHOUT_PRINTING_COMMENTS_LIST: &[&str] = &[
    // Prints the comments still unprinted after the body itself (`FormatProgramBody`)
    "Program",
    // A comment before `(` prints in the head, after the name (`function foo /**/ () {}`)
    "FormalParameters",
    // The body places its comments: between the head and `{` (`write_head_body_separator`),
    // dangling ones inside an empty `{}` (the class prints those for `ClassBody`)
    "FunctionBody",
    "ClassBody",
    // `try_statement.rs` splits the comments between the blocks and inside `catch ( )`
    "CatchParameter",
    "CatchClause",
    // Manually prints it because class's decorators can be appears before `export class Cls {}`.
    "ExportDeclaration",
    "ExportNamedDeclaration",
    "ExportFromDeclaration",
    "ExportDefaultDeclaration",
    // Print their own comments and suppression (JSX comments sit in `{}` children)
    "JSXElement",
    "JSXFragment",
    // Raw quasi text: a comment is never in it, the `${}` expressions own theirs
    "TemplateElement",
];

/// Nodes whose `write` prints their leading comments, as their order against a token the node adds matters.
const AST_NODE_WITHOUT_PRINTING_LEADING_COMMENTS_LIST: &[&str] = &[
    // Leading comments print behind the synthesized leading `|` (`type X = | /* c */ A`)
    "TSUnionType",
    // The ASI-guard semicolon prints before a leading type cast comment
    "ExpressionStatement",
];

/// TS types with a `NeedsParentheses` impl (`parentheses/ts_type.rs`),
/// so their `fmt` gets the formatter-added parentheses frame;
/// every `Expression` variant is added on top (`get_needs_parentheses_type_ids`).
const AST_NODE_NEEDS_PARENTHESES: &[&str] = &[
    "TSInferType",
    "TSConditionalType",
    "TSUnionType",
    "TSIntersectionType",
    "TSConstructorType",
    "TSTypeQuery",
    "TSFunctionType",
    "TSTypeOperator",
];

pub struct FormatterFormatGenerator;

define_generator!(FormatterFormatGenerator);

impl Generator for FormatterFormatGenerator {
    fn generate(&self, schema: &Schema, _codegen: &Codegen) -> Output {
        let parenthesis_type_ids = get_needs_parentheses_type_ids(schema);

        let impls = schema
            .structs_and_enums()
            .filter_map(|type_def| match type_def {
                StructOrEnum::Struct(struct_def)
                    if struct_def.visit.has_visitor() && !struct_def.builder.skip =>
                {
                    Some(generate_struct_implementation(struct_def, &parenthesis_type_ids, schema))
                }
                StructOrEnum::Enum(enum_def) if enum_def.visit.has_visitor() => {
                    Some(generate_enum_implementation(enum_def, schema))
                }
                _ => None,
            })
            .collect::<TokenStream>();

        let output = quote! {
            #![expect(clippy::match_same_arms)]
            use oxc_ast::ast::*;
            use oxc_formatter_core::Format;
            use oxc_span::GetSpan;

            ///@@line_break
            use crate::{
                formatter::{JsFormatContext, JsFormatter, JsFormatterExt as _, trivia::{format_leading_comments, format_trailing_comments}},
                parentheses::NeedsParentheses,
                ast_nodes::{AstNode, AstNodes},
                utils::{expression::{LeftSide, left_edge_comments_start}, suppressed::{FormatSuppressedNode, write_suppressed_expression}, typecast::{BindingComment, TypeCast, classify_type_cast, format_type_cast_comment_node, format_leading_comments_and_open_paren, format_outer_leading_comments_and_open_paren}},
                print::{FormatWrite, semicolon::{write_comments_inside_source_parens, write_suppressed_statement}},
            };

            #impls
        };

        Output::Rust { path: formatter_output_path("format"), tokens: output }
    }
}

fn generate_struct_implementation(
    struct_def: &StructDef,
    parenthesis_type_ids: &[TypeId],
    schema: &Schema,
) -> TokenStream {
    let type_ty = struct_def.ty(schema);
    let type_ty = quote! {
        AstNode::<'_, 'a, #type_ty>
    };

    let struct_name = struct_def.name();
    let do_not_print_comment = AST_NODE_WITHOUT_PRINTING_COMMENTS_LIST.contains(&struct_name);
    let do_not_print_leading_comment = do_not_print_comment
        || AST_NODE_WITHOUT_PRINTING_LEADING_COMMENTS_LIST.contains(&struct_name);

    let needs_parentheses = parenthesis_type_ids.contains(&struct_def.id);

    // For nodes that may get formatter-added parentheses,
    // leading comments are printed by the parentheses block below (ordering depends on the comments),
    // not as a standalone step.
    let leading_comments = (!do_not_print_leading_comment && !needs_parentheses).then(|| {
        quote! {
            self.format_leading_comments(f);
        }
    });
    let trailing_comments = (!do_not_print_comment).then(|| {
        quote! {
            self.format_trailing_comments(f);
        }
    });

    // An expression claims the comments in the dropped parens at its left edge,
    // and keeps one binding to what follows it inside the added parens; a type does neither
    let (leading_comments_start, binding_comment, suppressed_binding_comment) =
        if AST_NODE_NEEDS_PARENTHESES.contains(&struct_name) {
            let outside = quote! { BindingComment::Outside };
            (quote! { self.span().start }, outside.clone(), outside)
        } else {
            let node_ident = struct_def.ident();
            // No call starts inside their own parens
            let inside = if matches!(
                struct_name,
                "Function" | "Class" | "ArrowFunctionExpression" | "ObjectExpression"
            ) {
                quote! { BindingComment::InsideUnlessPure }
            } else {
                quote! { BindingComment::Inside }
            };
            // An `await` prints them itself
            let left_to_child = if struct_name == "AwaitExpression" {
                quote! { needs_parentheses }
            } else {
                quote! { needs_parentheses && LeftSide::of(&AstNodes::#node_ident(self), false).is_some() }
            };
            (
                quote! { left_edge_comments_start(&AstNodes::#node_ident(self), f) },
                quote! {
                    if #left_to_child {
                        BindingComment::LeftToChild
                    } else {
                        #inside
                    }
                },
                quote! { BindingComment::Inside },
            )
        };

    let bare_open_paren = quote! {
        let needs_parentheses = self.needs_parentheses(f);
        if needs_parentheses {
            "(".fmt(f);
        }
    };
    let needs_parentheses_before = if needs_parentheses {
        if do_not_print_comment {
            // The node owns ALL its comment printing (leading and trailing) in `write`;
            // keep the added paren bare and leave every comment to it.
            bare_open_paren.clone()
        } else if do_not_print_leading_comment {
            // The node prints its own leading comments in `write`,
            // but the ones that belong outside the formatter-added paren (source side / own-line) must
            // print first (`X & /* c */ (A | B)` keeps `c` outside).
            quote! {
                let needs_parentheses = self.needs_parentheses(f);
                format_outer_leading_comments_and_open_paren(self.span(), needs_parentheses, f);
            }
        } else {
            // A leading type cast comment must stay adjacent to the `(` of its cast target inside this node;
            // the helper prints the comments inside the added parentheses in that case,
            // or the cast would rebind to them.
            quote! {
                let needs_parentheses = self.needs_parentheses(f);
                format_leading_comments_and_open_paren(self.span(), #leading_comments_start, needs_parentheses, #binding_comment, Some(self.parent()), f);
            }
        }
    } else {
        quote! {}
    };

    let close_paren = |comments_inside: Option<TokenStream>| {
        needs_parentheses.then(|| {
            quote! {
                if needs_parentheses {
                    #comments_inside
                    ")".fmt(f);
                }
            }
        })
    };
    let needs_parentheses_after = close_paren(None);
    // A node re-printing its source pair keeps the comments inside it (see `write_comments_inside_source_parens`);
    // a node owning all its comment printing is left to its `write`
    let needs_parentheses_after_with_comments = close_paren((!do_not_print_comment).then(|| {
        quote! { write_comments_inside_source_parens(self.span(), self.parent(), f); }
    }));

    let fmt_implementation = {
        let write_call = quote! {
            self.write(f);
        };

        // `Program` can't be suppressed.
        // `JSXElement` and `JSXFragment` implement suppression formatting in their formatting logic.
        // Statements are decided before their own `fmt`
        // (the `Statement` fmt below hands them to `write_suppressed_statement` first, which owns their terminator);
        // the two export kinds are skipped here as well because their ignored range starts at a pre-`export` decorator,
        // which only `write_suppressed_statement` (via `statement_span`) knows.
        let suppressed_check = (!matches!(
            struct_name,
            "Program"
                | "JSXElement"
                | "JSXFragment"
                | "ExportDeclaration"
                | "ExportDefaultDeclaration"
        ))
        .then(|| quote! { let is_suppressed = f.comments().is_span_suppressed(self.span()); });

        // Expression-shaped nodes (formatter parens + own comment printing) hand the whole suppressed sequence to one owner,
        // so the cast-target decision is made once while every comment is still unprinted (see `write_suppressed_expression`).
        // A node that prints its own leading comments never runs its `write` when suppressed, so it takes the same path.
        let suppressed_expression_return =
            (suppressed_check.is_some() && needs_parentheses).then(|| {
                quote! {
                    if is_suppressed {
                        write_suppressed_expression(
                            self.span(),
                            self.needs_parentheses(f),
                            #suppressed_binding_comment,
                            f,
                        );
                        self.format_trailing_comments(f);
                        return;
                    }
                }
            });

        let write_implementation =
            if suppressed_check.is_none() || suppressed_expression_return.is_some() {
                write_call
            } else {
                // When `fmt` doesn't print leading comments itself, the suppressed path prints them here.
                let suppressed_write_call = if do_not_print_leading_comment {
                    quote! {
                        format_leading_comments(self.span()).fmt(f);
                        FormatSuppressedNode(self.span()).fmt(f);
                    }
                } else {
                    quote! {
                        FormatSuppressedNode(self.span()).fmt(f);
                    }
                };
                let suppressed_trailing_comments = do_not_print_comment.then(|| {
                    quote! {
                        self.format_trailing_comments(f);
                    }
                });
                quote! {
                    if is_suppressed {
                        #suppressed_write_call
                        #suppressed_trailing_comments
                    } else {
                        #write_call
                    }
                }
            };

        let type_cast_comment_formatting = needs_parentheses.then(|| {
            let is_object_or_array_argument =
                if matches!(struct_def.name.as_str(), "ObjectExpression" | "ArrayExpression") {
                    quote! {
                        true
                    }
                } else {
                    quote! { false }
                };

            // A suppressed node returned above, so no guard is needed here
            quote! {
                if format_type_cast_comment_node(self, #is_object_or_array_argument, f) {
                    return;
                }
            }
        });

        // Most nodes have no comment near them: skip all of the comment handling below.
        // Only nodes that may get parentheses can be a cast target
        let quiet = (suppressed_check.is_some() && !do_not_print_leading_comment).then(|| {
            let open_paren = needs_parentheses.then_some(&bare_open_paren);
            // The type cast handling it skips (`format_type_cast_comment_node`, `format_leading_comments_and_open_paren`)
            let no_type_cast = needs_parentheses.then(|| {
                quote! {
                    debug_assert!(
                        matches!(classify_type_cast(self.span(), f), TypeCast::None),
                        "a quiet node is in a type cast"
                    );
                }
            });
            quote! {
                if f.comments().is_quiet(self.span(), || self.parent.span(), self.following_span_start, #needs_parentheses) {
                    #no_type_cast
                    #open_paren
                    self.write(f);
                    #needs_parentheses_after
                    return;
                }
            }
        });

        if !needs_parentheses && trailing_comments.is_none() {
            quote! {
                #suppressed_check
                #type_cast_comment_formatting
                #write_implementation
            }
        } else {
            quote! {
                #quiet
                #suppressed_check
                #suppressed_expression_return
                #type_cast_comment_formatting
                #leading_comments
                #needs_parentheses_before
                #write_implementation
                #needs_parentheses_after_with_comments
                #trailing_comments
            }
        }
    };

    quote! {
        ///@@line_break
        impl<'a> Format<'a, JsFormatContext<'a>> for #type_ty {
            fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
                #fmt_implementation
            }
        }
    }
}

fn generate_enum_implementation(enum_def: &EnumDef, schema: &Schema) -> TokenStream {
    let enum_ident = enum_def.ident();
    let enum_ty = enum_def.ty(schema);

    let variant_match_arms = enum_def.variants.iter().map(|variant| {
        let variant_name = &variant.ident();
        let field_type = variant.field_type(schema).unwrap();
        let node_type =
            field_type.maybe_inner_type(schema).map_or_else(|| field_type.ident(), TypeDef::ident);

        Some(quote! {
            #enum_ident::#variant_name(inner) => {
                AstNode::<#node_type> {
                    inner,
                    parent,
                    following_span_start: self.following_span_start,
                }.fmt(f);
            },
        })
    });

    let inherits_match_arms = enum_def.inherits_enums(schema).map(|inherits_type| {
        let inherits_ident = inherits_type.ident();
        let inherits_snake_name = inherits_type.snake_name();
        let match_ident = format_ident!("match_{inherits_snake_name}");

        let to_fn_ident = format_ident!("to_{inherits_snake_name}");
        let match_arm = quote! {
            it @ #match_ident!(#enum_ident) => {
                let inner = it.#to_fn_ident();
                AstNode::<#inherits_ident> {
                    inner,
                    parent,
                    following_span_start: self.following_span_start,
                }.fmt(f);
            },
        };

        match_arm
    });

    let node_type = quote! { AstNode<'_, 'a, #enum_ty> };

    let inline_trailing_suppression = match enum_def.name() {
        "Statement" => {
            // A suppressed statement (leading or trailing comment) prints its content verbatim
            // and hands its terminator back to the formatter, decided once per statement here.
            quote! {
                if write_suppressed_statement(self, f) {
                    format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
                        .fmt(f);
                    return;
                }
            }
        }
        _ => quote! {},
    };

    // Every variant of `Expression` implements `NeedsParentheses`, see `get_needs_parentheses_type_ids`
    let needs_parentheses_impl =
        (enum_def.name() == "Expression").then(|| generate_needs_parentheses(enum_def, schema));

    quote! {
        ///@@line_break
        impl<'a> Format<'a, JsFormatContext<'a>> for #node_type {
            #[inline]
            fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
                #inline_trailing_suppression
                let parent = self.parent;
                match self.inner {
                    #(#variant_match_arms)*
                    #(#inherits_match_arms)*
                }
            }
        }

        #needs_parentheses_impl
    }
}

/// Dispatches `needs_parentheses` to the variant in a single match.
fn generate_needs_parentheses(enum_def: &EnumDef, schema: &Schema) -> TokenStream {
    let enum_ident = enum_def.ident();
    let enum_ty = enum_def.ty(schema);

    let match_arms = enum_def.all_variants(schema).map(|variant| {
        let variant_name = variant.ident();
        let node_type = variant.field_type(schema).unwrap().innermost_type(schema).ident();
        quote! {
            #enum_ident::#variant_name(inner) => AstNode::<#node_type> {
                inner,
                parent: self.parent,
                following_span_start: self.following_span_start,
            }.needs_parentheses(f),
        }
    });

    quote! {
        ///@@line_break
        impl<'a> NeedsParentheses<'a> for AstNode<'_, 'a, #enum_ty> {
            fn needs_parentheses(&self, f: &JsFormatter<'_, 'a>) -> bool {
                match self.inner {
                    #(#match_arms)*
                }
            }
        }
    }
}

/// Get [`TypeId`]s of types which do not have a following node.
fn get_needs_parentheses_type_ids(schema: &Schema) -> Vec<TypeId> {
    let mut type_ids =
        AST_NODE_NEEDS_PARENTHESES.iter().map(|&name| schema.type_names[name]).collect::<Vec<_>>();

    let expression_enum = schema.type_by_name("Expression").as_enum().unwrap();
    type_ids.extend(
        expression_enum
            .all_variants(schema)
            .filter_map(|variant| variant.field_type(schema))
            .map(|variant_type| variant_type.innermost_type(schema).id()),
    );

    type_ids
}
