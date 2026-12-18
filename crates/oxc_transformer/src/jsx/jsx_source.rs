//! React JSX Source
//!
//! This plugin adds `__source` attribute to JSX elements.
//!
//! > This plugin is included in `preset-react`.
//!
//! ## Example
//!
//! Input:
//! ```js
//! <div>foo</div>;
//! <Bar>foo</Bar>;
//! <>foo</>;
//! ```
//!
//! Output:
//! ```js
//! var _jsxFileName = "<CWD>/test.js";
//! <div __source={
//!     { fileName: _jsxFileName, lineNumber: 1, columnNumber: 1 }
//! }>foo</div>;
//! <Bar __source={
//!     { fileName: _jsxFileName, lineNumber: 2, columnNumber: 1 }
//! }>foo</Bar>;
//! <>foo</>;
//! ```
//!
//! ## Implementation
//!
//! Implementation based on [@babel/plugin-transform-react-jsx-source](https://babeljs.io/docs/babel-plugin-transform-react-jsx-source).
//!
//! ## References:
//!
//! * Babel plugin implementation: <https://github.com/babel/babel/blob/v7.26.2/packages/babel-plugin-transform-react-jsx-source/src/index.ts>

use oxc_ast::ast::*;
use oxc_span::SPAN;
use oxc_syntax::{
    line_terminator::{LS_LAST_2_BYTES, LS_OR_PS_FIRST_BYTE, PS_LAST_2_BYTES},
    symbol::SymbolFlags,
};
use oxc_traverse::{BoundIdentifier, Traverse};

use crate::{context::TraverseCtx, state::TransformState};

const SOURCE: &str = "__source";
const FILE_NAME_VAR: &str = "jsxFileName";

pub struct JsxSource<'a> {
    filename_var: Option<BoundIdentifier<'a>>,
    line_starts: Vec<u32>,
    scanned: u32,
}

impl JsxSource<'_> {
    pub fn new() -> Self {
        Self { filename_var: None, line_starts: Vec::new(), scanned: 0 }
    }
}

impl<'a> Traverse<'a, TransformState<'a>> for JsxSource<'a> {
    fn exit_program(&mut self, _program: &mut Program<'a>, ctx: &mut TraverseCtx<'a>) {
        if let Some(stmt) = self.get_filename_var_statement(ctx) {
            ctx.state.top_level_statements.insert_statement(stmt);
        }
    }

    fn enter_jsx_opening_element(
        &mut self,
        elem: &mut JSXOpeningElement<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        self.add_source_attribute(elem, ctx);
    }
}

impl<'a> JsxSource<'a> {
    /// Get line and column from offset and source text.
    ///
    /// Line number starts at 1.
    /// Column number is in UTF-16 characters, and starts at 1.
    ///
    /// This matches Babel's output.
    #[expect(clippy::cast_possible_truncation)]
    pub fn get_line_column(&mut self, offset: u32, ctx: &TraverseCtx<'a>) -> (u32, u32) {
        let source_text = ctx.state.source_text;
        let line = if offset > self.scanned {
            let bytes = source_text.as_bytes();
            let range = &bytes[self.scanned as usize..offset as usize];
            for relative in memchr::memchr3_iter(b'\n', b'\r', LS_OR_PS_FIRST_BYTE, range) {
                let index = relative + self.scanned as usize;
                let start = match bytes[index] {
                    b'\r' if bytes.get(index + 1) == Some(&b'\n') => continue,
                    LS_OR_PS_FIRST_BYTE => {
                        let suffix = [bytes[index + 1], bytes[index + 2]];
                        if !matches!(suffix, LS_LAST_2_BYTES | PS_LAST_2_BYTES) {
                            continue;
                        }
                        index + 3
                    }
                    _ => index + 1,
                };
                if start < bytes.len() {
                    self.line_starts.push(start as u32);
                }
            }
            self.scanned = offset;
            self.line_starts.len()
        } else {
            self.line_starts.partition_point(|&start| start <= offset)
        };
        let line_start = if line == 0 { 0 } else { self.line_starts[line - 1] as usize };
        let column = source_text[line_start..offset as usize].encode_utf16().count();
        (line as u32 + 1, column as u32 + 1)
    }

    pub fn get_object_property_kind_for_jsx_plugin(
        &mut self,
        line: u32,
        column: u32,
        ctx: &mut TraverseCtx<'a>,
    ) -> ObjectPropertyKind<'a> {
        let key = PropertyKey::new_static_identifier(SPAN, SOURCE, ctx);
        let value = self.get_source_object(line, column, ctx);
        ObjectPropertyKind::new_object_property(SPAN, key, value, false, ctx)
    }

    /// `<sometag __source={ { fileName: 'this/file.js', lineNumber: 10, columnNumber: 1 } } />`
    ///           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    fn add_source_attribute(
        &mut self,
        elem: &mut JSXOpeningElement<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        // Don't add `__source` if this node was generated
        if elem.span.is_unspanned() {
            return;
        }

        // Don't add `__source` if it already exists
        if elem.attributes.iter().any(|item| {
            matches!(item, JSXAttributeItem::Attribute(attribute)
                if matches!(&attribute.name, JSXAttributeName::Identifier(ident) if ident.name == SOURCE))
        }) {
            return;
        }

        let key = JSXAttributeName::new_identifier(SPAN, SOURCE, ctx);
        let (line, column) = self.get_line_column(elem.span.start, ctx);
        let object = self.get_source_object(line, column, ctx);
        let value =
            JSXAttributeValue::new_expression_container(SPAN, JSXExpression::from(object), ctx);
        let attribute_item = JSXAttributeItem::new_attribute(SPAN, key, Some(value), ctx);
        elem.attributes.push(attribute_item);
    }

    #[expect(clippy::cast_lossless)]
    pub fn get_source_object(
        &mut self,
        line: u32,
        column: u32,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let filename = {
            let key = PropertyKey::new_static_identifier(SPAN, "fileName", ctx);
            let value = self.get_filename_var(ctx).create_read_expression(ctx);
            ObjectPropertyKind::new_object_property(SPAN, key, value, false, ctx)
        };

        let line_number = {
            let key = PropertyKey::new_static_identifier(SPAN, "lineNumber", ctx);
            let value = Expression::new_numeric_literal(SPAN, line as f64, None, ctx);
            ObjectPropertyKind::new_object_property(SPAN, key, value, false, ctx)
        };

        let column_number = {
            let key = PropertyKey::new_static_identifier(SPAN, "columnNumber", ctx);
            let value = Expression::new_numeric_literal(SPAN, column as f64, None, ctx);
            ObjectPropertyKind::new_object_property(SPAN, key, value, false, ctx)
        };

        Expression::new_object_expression(SPAN, [filename, line_number, column_number], ctx)
    }

    pub fn get_filename_var_statement(&self, ctx: &TraverseCtx<'a>) -> Option<Statement<'a>> {
        let decl = self.get_filename_var_declarator(ctx)?;

        let var_decl = Statement::new_variable_declaration(
            SPAN,
            VariableDeclarationKind::Var,
            [decl],
            false,
            ctx,
        );
        Some(var_decl)
    }

    pub fn get_filename_var_declarator(
        &self,
        ctx: &TraverseCtx<'a>,
    ) -> Option<VariableDeclarator<'a>> {
        let filename_var = self.filename_var.as_ref()?;

        let id = filename_var.create_binding_pattern(ctx);
        let source_path = Str::from_str_in(&ctx.state.source_path.to_string_lossy(), ctx);
        let init = Expression::new_string_literal(SPAN, source_path, None, ctx);
        let decl = VariableDeclarator::new(SPAN, id, None, Some(init), false, ctx);
        Some(decl)
    }

    fn get_filename_var(&mut self, ctx: &mut TraverseCtx<'a>) -> &BoundIdentifier<'a> {
        self.filename_var.get_or_insert_with(|| {
            ctx.generate_uid_in_root_scope(FILE_NAME_VAR, SymbolFlags::FunctionScopedVariable)
        })
    }
}
