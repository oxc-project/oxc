//! Angular: the JS of a template (`{{ }}`, `[a]`, `[(a)]`, `(a)`, `*a`, `{{ }}` in another attribute's value, block parameters, `@let`),
//! formatted by the session's dispatcher as TS fragments, split as the parser reads it ([`AngularExpression`] and the rest):
//! each expression is dispatched, its pipes written as JS reads them ([`encode`]),
//! Angular's own syntax around them (comments, `;`, microsyntax, block parameters) prints here.
//! A piece the dispatcher does not format leaves what holds it as written: the value, a block's parameters, a `{{ }}`, a `@let`'s value up to its `;`;
//! as one naming a JS reserved word does (apps/oxfmt/DIVERGENCES.md#js-in-angular-reserved-word-as-written), which TS reads otherwise,
//! or holding a pipe the parser leaves in the code (apps/oxfmt/DIVERGENCES.md#js-in-angular-unsplit-pipe-as-written).

use oxc_allocator::{ArenaVec, StringBuilder};
use oxc_formatter_core::{
    Format, FormatElement,
    builders::{
        FormatWith, expand_parent, group, indent, line_suffix, soft_block_indent,
        soft_line_break_or_space, soft_space_or_block_indent, space, text,
    },
    dispatch_fragment_ir, format_args, write,
};
use oxc_htmlish_parser::{
    Dialect, Span,
    ast::{
        AngularAction, AngularAttribute, AngularBlock, AngularBlockKind, AngularBlockParameterKind,
        AngularCode, AngularExpression, AngularLetDeclaration, AngularNestedPipe,
        AngularTemplateBinding, AngularValueInterpolation, Attribute, AttributeKind, Interpolation,
        NodeId,
    },
};

use super::{
    HtmlishFormatter, embed, format_ir, format_once, format_with,
    quote::{self, quoted_piece, unescaped},
};
use crate::{context::HtmlishFormatContext, tree::Tree};

mod block;

pub use block::write_block;

/// Parent→child context for a JS fragment of an Angular template, dispatched as TS: what it is.
///
/// The host translates it into JS's `JsRoot` and `JsEmbeddedIn`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JsInAngularTemplate {
    /// The code of `{{ }}` (all of it, but its comment): an expression the interpolation lays out.
    Interpolation,
    /// A binding's value (`[a]`, `[(a)]`, `bind-a`, a lone expression of `*a`) without a pipe or a comment:
    /// an expression in a `"`-quoted attribute value, whose strings print in `'`;
    /// an object, an array, a string or a template literal hugs the quotes.
    /// `tailwind_classes`: its strings are Tailwind classes (`TailwindAttributes::binds`).
    /// `alias`: the lone expression's alias, ` as x` after the code in its layout (`{⏎  a: 1,⏎} as x`, as Prettier prints it).
    Binding { tailwind_classes: bool, alias: Option<Span> },
    /// A `{{ }}` in another attribute's value (`title="Hi {{ name }}"`): an expression it lays out.
    ValueInterpolation,
    /// A piece of code in a block's parameters or `@let`'s value, which this module lays out:
    /// no attribute's value, its strings in the configured quote.
    BlockPiece,
    /// A piece of code in an attribute's value, which this module lays out:
    /// a binding's with a pipe or a comment, a statement of `(a)`, an expression of `*a` among others.
    /// `tailwind_classes`: as [`Binding`](Self::Binding)'s.
    AttributePiece { tailwind_classes: bool },
}

impl JsInAngularTemplate {
    /// In a `"`-quoted attribute value: its quote entities read back and `"` escaped.
    pub const fn in_html_attribute(self) -> bool {
        !matches!(self, Self::Interpolation | Self::BlockPiece)
    }

    /// The length of the alias text the code ends in, as `dispatch_piece` joins it (JS's `ExpressionRoot::host_suffix`).
    pub const fn suffix_len(self) -> usize {
        match self {
            Self::Binding { alias: Some(alias), .. } => {
                ALIAS.len() + (alias.end - alias.start) as usize
            }
            _ => 0,
        }
    }
}

/// `;` and a line, between statements or a block's parameters.
pub(super) const SEPARATOR: FormatWith<fn(&mut HtmlishFormatter<'_, '_>)> =
    format_with(|f| write!(f, [";", soft_line_break_or_space()]));

/// What precedes an alias after the code ([`JsInAngularTemplate::Binding`]).
const ALIAS: &str = " as ";

/// A piece of code formatted as `part`, its alias after it ([`JsInAngularTemplate::suffix_len`] measures it);
/// `None` when the dispatcher leaves it as written.
fn dispatch_piece<'a>(
    part: JsInAngularTemplate,
    piece: &'a str,
    f: &HtmlishFormatter<'_, 'a>,
) -> Option<Ir<'a>> {
    let piece = match part {
        JsInAngularTemplate::Binding { alias: Some(alias), .. } => {
            let alias = alias.slice(f.context().tree().source());
            let with_alias = f.allocator().alloc_concat_strs_array([piece, ALIAS, alias]);
            debug_assert_eq!(with_alias.len() - piece.len(), part.suffix_len());
            with_alias
        }
        _ => piece,
    };
    part.dispatch(piece, f)
}

/// The only ways this module dispatches a piece.
impl JsInAngularTemplate {
    /// `piece` formatted as TS, an attribute value's quote entities read back.
    fn dispatch<'a>(self, piece: &'a str, f: &HtmlishFormatter<'_, 'a>) -> Option<Ir<'a>> {
        if self.in_html_attribute() {
            embed::dispatch_attribute_value(code_language(f), &self, unescaped(piece, f), f)
        } else {
            dispatch_fragment_ir(f, code_language(f), piece, Some(&self))
        }
    }

    /// Writes an attribute's whole `value` formatted as TS, quoted; `false` to print it as written.
    fn write_attribute_value<'a>(self, value: &'a str, f: &mut HtmlishFormatter<'_, 'a>) -> bool {
        embed::write_attribute_value(code_language(f), &self, value, f)
    }
}

/// TS ([`Tree::code_language`]).
fn code_language(f: &HtmlishFormatter<'_, '_>) -> &'static str {
    f.context().tree().code_language()
}

type Ir<'a> = ArenaVec<'a, FormatElement<'a>>;

/// `{{ }}`'s expression (`source`, parsed as `expression`) formatted; `None` to print it as written:
/// Angular decodes a character reference before it reads the code, as Vue does (`vue::dispatch_interpolation`).
pub fn format_interpolation<'a>(
    source: &str,
    expression: Option<&AngularExpression<'_>>,
    f: &HtmlishFormatter<'_, 'a>,
) -> Option<impl Format<'a, HtmlishFormatContext<'a>> + use<'a>> {
    if Interpolation::decodes_quote(source, Dialect::Angular) {
        return None;
    }
    let part = JsInAngularTemplate::Interpolation;
    Some(Parts::dispatch(expression?, part, f)?.format())
}

/// An Angular binding's, action's or interpolated value, written formatted (`Some(true)`)
/// or for the caller to print as written (`Some(false)`), as Prettier prints one that does not format; `None` for no such value.
pub fn write_value<'a>(
    t: &'a Tree<'a>,
    element: NodeId,
    attribute: &'a Attribute<'a>,
    raw: &'a str,
    f: &mut HtmlishFormatter<'_, 'a>,
) -> Option<bool> {
    let AttributeKind::Angular(kind) = &attribute.kind else { return None };
    Some(match kind {
        // No code, which a binding reads alike however much whitespace (an action reports it)
        AngularAttribute::Property(..) | AngularAttribute::TwoWay(..)
            if raw.trim_ascii().is_empty() =>
        {
            write!(f, "\"\"");
            true
        }
        AngularAttribute::Property(expression, _) => {
            let tailwind = t.tailwind().is_some_and(|tailwind| {
                tailwind.binds(kind.target(attribute.name).slice(t.source()))
            });
            write_binding(expression.as_deref(), raw, tailwind, f)
        }
        // A two-way binding's value reads as a property binding's
        AngularAttribute::TwoWay(expression, _) => {
            write_binding(expression.as_deref(), raw, false, f)
        }
        AngularAttribute::Event(action, _) => write_action(action.as_deref(), f),
        AngularAttribute::Template(bindings) => {
            write_template_bindings(bindings.as_deref().map(|b| b.as_slice()), raw, f)
        }
        AngularAttribute::Interpolation(interpolations) => {
            !t.keeps_angular_value(element, attribute)
                && write_value_interpolations(attribute, interpolations, f)
        }
        // `i18n` / `i18n-x`, a translation marker whose value is HTML's
        AngularAttribute::I18n => return None,
    })
}

/// Writes a binding's (unescaped) `value` formatted, quoted; `false` to print it as written.
/// `tailwind_classes`: its strings are Tailwind classes.
fn write_binding<'a>(
    expression: Option<&AngularExpression<'_>>,
    value: &'a str,
    tailwind_classes: bool,
    f: &mut HtmlishFormatter<'_, 'a>,
) -> bool {
    let Some(expression) = expression else { return false };
    let part = JsInAngularTemplate::Binding { tailwind_classes, alias: None };
    // The whole value, its quote entities read back by the caller, which an object or an array hugs
    if expression.pipes.is_empty()
        && expression.comment.is_none()
        && expression.code.nested.is_empty()
    {
        return part.write_attribute_value(value, f);
    }
    let Some(parts) = Parts::dispatch(expression, part, f) else { return false };
    // Pipes (in parens all of the code too: `(a | p)`) or a comment lay out around the code
    if expression.pipes.is_empty() && parts.comment.is_none() {
        quote::write_quoted(&parts.format(), f);
    } else {
        quote::write_quoted(&soft_block_indent(&parts.format()), f);
    }
    true
}

/// Writes an action's (`(a)`'s) statements formatted, quoted, `; ` between them (none after the last, which Angular reads alike),
/// each on a line of its own when they break; `false` to print it as written.
/// An object or an array does not hug the quotes (as Prettier prints it).
fn write_action(action: Option<&AngularAction<'_>>, f: &mut HtmlishFormatter<'_, '_>) -> bool {
    let Some(action) = action else { return false };
    let source = f.context().tree().source();
    let Some(statements) = action
        .statements
        .iter()
        .map(|statement| {
            let part = JsInAngularTemplate::AttributePiece { tailwind_classes: false };
            dispatch_piece(part, statement.span.slice(source), f)
        })
        .collect::<Option<Vec<_>>>()
    else {
        return false;
    };
    let comment = action.comment.map(|comment| comment.slice(source));
    let statements = format_once(move |f| {
        let chain = format_once(move |f| {
            f.join_with(SEPARATOR).entries(statements.into_iter().map(format_ir));
        });
        write!(f, group(&chain));
        write_comment(comment, f);
    });
    quote::write_quoted(&soft_block_indent(&statements), f);
    true
}

/// Writes another attribute's value (`title="Hi {{ name }}"`) quoted: its text as written, each `{{ }}` formatted,
/// on lines of its own when it breaks (as Prettier prints it); `false` to print it as written, where none formats.
fn write_value_interpolations<'a>(
    attribute: &Attribute<'_>,
    interpolations: &[AngularValueInterpolation<'_>],
    f: &mut HtmlishFormatter<'_, 'a>,
) -> bool {
    let source = f.context().tree().source();
    let Some(value) = attribute.value else { return false };
    // Each `{{ }}` formatted; one that is not prints as written, as the text around it
    let parts: Vec<_> = interpolations
        .iter()
        .filter_map(|interpolation| {
            let expression = interpolation.angular.as_deref()?;
            Some((
                interpolation,
                Parts::dispatch(expression, JsInAngularTemplate::ValueInterpolation, f)?,
            ))
        })
        .collect();
    if parts.is_empty() {
        return false;
    }
    // The text around each `{{ }}`, as written, for `"` quotes
    let text_between = |start: u32, end: u32, f: &HtmlishFormatter<'_, 'a>| {
        quoted_piece(unescaped(&source[start as usize..end as usize], f), f)
    };
    let mut start = value.span.start;
    write!(f, "\"");
    for (interpolation, parts) in parts {
        let before = text_between(start, interpolation.expression.start - 2, f);
        let parts = parts.format();
        write!(
            f,
            [text(before), group(&format_args!("{{", soft_space_or_block_indent(&parts), "}}"))]
        );
        start = interpolation.expression.end + 2;
    }
    let after = text_between(start, value.span.end, f);
    write!(f, [text(after), "\""]);
    true
}

/// Writes a structural directive's value (`*ngFor`) formatted, quoted: its bindings as Prettier prints them,
/// `;` between them (a space before `of`), a `:` after a key but `of`, `then`, `else` and `track`,
/// each key as written (apps/oxfmt/DIVERGENCES.md#js-in-angular-microsyntax-keys-as-written);
/// the directive's own expression alone as a binding's value (`value`, its quote entities read back);
/// `false` to print it as written.
fn write_template_bindings<'a>(
    bindings: Option<&'a [AngularTemplateBinding<'a>]>,
    value: &'a str,
    f: &mut HtmlishFormatter<'_, 'a>,
) -> bool {
    let source = f.context().tree().source();
    let bindings = match bindings {
        // `*ngFor`'s own expression, which is none
        Some(
            [
                AngularTemplateBinding::Expression {
                    key: None, expression: None, alias: None, ..
                },
                rest @ ..,
            ],
        ) => rest,
        Some(bindings) => bindings,
        None => return false,
    };
    match bindings {
        [] => return false,
        [AngularTemplateBinding::Expression { key: None, angular, alias: None, .. }] => {
            return write_binding(angular.as_deref(), value, false, f);
        }
        // With an alias, it lays out as a binding's value, the alias in its layout;
        // with a pipe or a comment, which `Parts::dispatch` refuses, as the other bindings do
        [
            AngularTemplateBinding::Expression {
                key: None,
                angular: Some(angular),
                alias: Some(alias),
                ..
            },
        ] => {
            let part =
                JsInAngularTemplate::Binding { tailwind_classes: false, alias: Some(*alias) };
            if let Some(parts) = Parts::dispatch(angular, part, f) {
                quote::write_quoted(&parts.format(), f);
                return true;
            }
        }
        _ => {}
    }
    // Each expression's, by binding
    let Some(parts) = bindings
        .iter()
        .map(|binding| match binding {
            // The directive's own key without an expression, which is none
            AngularTemplateBinding::Expression { key: None, expression: None, .. } => None,
            AngularTemplateBinding::Expression { expression: Some(_), angular, .. } => {
                let parts = Parts::dispatch(
                    angular.as_deref()?,
                    JsInAngularTemplate::AttributePiece { tailwind_classes: false },
                    f,
                )?;
                Some(Some(parts))
            }
            _ => Some(None),
        })
        .collect::<Option<Vec<_>>>()
    else {
        return false;
    };
    let directive_first =
        matches!(bindings[0], AngularTemplateBinding::Expression { key: None, .. });
    let of_second = matches!(
        bindings.get(1),
        Some(AngularTemplateBinding::Expression { key: Some(key), .. }) if key.slice(source) == "of"
    );
    let bindings = format_once(move |f| {
        for (i, (binding, parts)) in bindings.iter().zip(parts).enumerate() {
            let of = i == 1 && of_second;
            if i > 0 {
                if of {
                    write!(f, space());
                } else {
                    write!(f, [";", soft_line_break_or_space()]);
                }
            }
            match binding {
                AngularTemplateBinding::Expression { key, alias, .. } => {
                    if let Some(key) = key.map(|key| key.slice(source)) {
                        // Prettier's `shouldNotPrintColon`; a key alone (`b` of `*ngIf="a; b"`) none
                        let no_colon = of
                            || (key == "track" && (of_second || (directive_first && i == 2)))
                            || (directive_first && matches!(key, "then" | "else" | "as"));
                        write!(f, text(key));
                        if parts.is_some() {
                            write!(f, if no_colon { " " } else { ": " });
                        }
                    }
                    if let Some(parts) = parts {
                        parts.write(f);
                    }
                    if let Some(alias) = alias {
                        write!(f, [ALIAS, text(alias.slice(source))]);
                    }
                }
                AngularTemplateBinding::Let { name, value } => {
                    write!(f, ["let ", text(name.slice(source))]);
                    if let Some(value) = value {
                        write!(f, [" = ", text(value.slice(source))]);
                    }
                }
                AngularTemplateBinding::As { key, alias } => {
                    write!(f, [text(key.slice(source)), ALIAS, text(alias.slice(source))]);
                }
            }
        }
    });
    // The items break with the value's group, every one on a line of its own (as Prettier prints them)
    quote::write_quoted(&soft_block_indent(&bindings), f);
    true
}

/// A block's parameters formatted, where every expression in them formats (`@if`'s, `@else if`'s, `@for`'s, `@switch`'s, `@case`'s,
/// `@defer`'s `when` and `viewport` options, the rest of `@defer`'s as Angular splits them):
/// in parens, `; ` between them, on lines of their own when they break (as Prettier prints them);
/// `None` to print them as written, as the other blocks' are, which hold no expression (`@placeholder (minimum 1s)`).
pub fn format_block_parameters<'a>(
    block: &'a AngularBlock<'a>,
    f: &HtmlishFormatter<'_, 'a>,
) -> Option<impl Format<'a, HtmlishFormatContext<'a>> + use<'a>> {
    // Where embedded languages are not formatted (`embeddedLanguageFormatting: off`), every block's parameters print as written, as their code does
    if block.parameters.is_empty() || !f.session().formats_embedded_languages() {
        return None;
    }
    let source = f.context().tree().source();
    let dispatch = |angular: &AngularExpression<'_>| {
        Parts::dispatch(angular, JsInAngularTemplate::BlockPiece, f)
    };
    // Each parameter's expressions, in order: `on`'s are its `viewport` options
    let parts = block
        .parameters
        .iter()
        .map(|parameter| match &parameter.kind {
            // `@defer`'s parameters are read one by one: one that holds no expression (`hydrate never`),
            // or one Angular reports (`on idle viewport`), prints as written next to the others.
            // The keywords of `hydrate never`, `name x`, `@placeholder`'s `minimum 1s` could print one space apart,
            // and `@boundary`'s `@error (when x)` format as `@defer`'s `when`, once the parser reads them
            AngularBlockParameterKind::Plain(None) if block.kind == AngularBlockKind::Defer => {
                Some(vec![])
            }
            AngularBlockParameterKind::Plain(angular)
            | AngularBlockParameterKind::ForOf { angular, .. }
            | AngularBlockParameterKind::Track { angular, .. }
            | AngularBlockParameterKind::When { angular, .. } => {
                Some(vec![dispatch(angular.as_deref()?)?])
            }
            AngularBlockParameterKind::On { triggers, .. } => triggers
                .iter()
                .filter_map(|trigger| trigger.options.as_deref())
                .map(dispatch)
                .collect(),
            AngularBlockParameterKind::Let(_) | AngularBlockParameterKind::As { .. } => {
                Some(vec![])
            }
        })
        .collect::<Option<Vec<_>>>()?;
    let parameters = format_once(move |f| {
        let mut join = f.join_with(SEPARATOR);
        for (parameter, parts) in block.parameters.iter().zip(parts) {
            join.entry(&format_once(move |f| {
                let mut parts = parts.into_iter();
                match &parameter.kind {
                    AngularBlockParameterKind::Let(variables) => {
                        write!(f, "let ");
                        for (i, variable) in variables.iter().enumerate() {
                            if i > 0 {
                                write!(f, ", ");
                            }
                            let (name, value) =
                                (variable.name.slice(source), variable.value.slice(source));
                            write!(f, [text(name), " = ", text(value)]);
                        }
                    }
                    AngularBlockParameterKind::As { alias } => {
                        write!(f, ["as ", text(alias.slice(source))]);
                    }
                    AngularBlockParameterKind::ForOf { item, .. } => {
                        write!(f, [text(item.slice(source)), " of "]);
                    }
                    AngularBlockParameterKind::Track { .. } => write!(f, "track "),
                    AngularBlockParameterKind::When { prefix, .. } => {
                        if let Some(prefix) = prefix {
                            write!(f, [text(prefix.slice(source)), " "]);
                        }
                        write!(f, "when ");
                    }
                    // `on a, b(x, y)`
                    AngularBlockParameterKind::On { prefix, triggers, .. } => {
                        if let Some(prefix) = prefix {
                            write!(f, [text(prefix.slice(source)), " "]);
                        }
                        write!(f, "on ");
                        for (i, trigger) in triggers.iter().enumerate() {
                            if i > 0 {
                                write!(f, ", ");
                            }
                            write!(f, text(trigger.name.slice(source)));
                            let Some(parameters) = &trigger.parameters else { continue };
                            write!(f, "(");
                            for (i, parameter) in parameters.iter().enumerate() {
                                if i > 0 {
                                    write!(f, ", ");
                                }
                                if i == 0
                                    && trigger.options.is_some()
                                    && let Some(options) = parts.next()
                                {
                                    options.write(f);
                                } else {
                                    write!(f, text(parameter.slice(source)));
                                }
                            }
                            write!(f, ")");
                        }
                    }
                    AngularBlockParameterKind::Plain(None) => {
                        write!(f, text(parameter.span.slice(source)).without_expand_parent());
                    }
                    AngularBlockParameterKind::Plain(Some(_)) => {}
                }
                for parts in parts {
                    parts.write(f);
                }
            }));
        }
        join.finish();
    });
    Some(format_once(move |f| {
        write!(f, group(&format_args!("(", soft_block_indent(&parameters), ")")));
    }))
}

/// Writes `@let name = value;`, breaking after the `=` (as Prettier prints it),
/// its value formatted, or as written up to the `;` where it does not format (`embeddedLanguageFormatting: off`, a comment in it);
/// `end` is the declaration's, past its `;`.
/// `false` to print it all as written, where Angular reads no declaration: no name, an error in the value
/// (apps/oxfmt/DIVERGENCES.md#js-in-angular-unread-code-as-written).
/// The `;` ends it whatever `semi` says: Angular's lexer ends the value there.
pub fn write_let(
    declaration: &AngularLetDeclaration<'_>,
    end: u32,
    f: &mut HtmlishFormatter<'_, '_>,
) -> bool {
    let source = f.context().tree().source();
    if declaration.name.is_empty() {
        return false;
    }
    let Some(angular) = declaration.angular.as_deref() else { return false };
    let name = declaration.name.slice(source);
    // A formatted comment would print after the `;`, in the text (apps/oxfmt/DIVERGENCES.md#js-in-angular-let-comment-as-written)
    let parts = if angular.comment.is_none() {
        Parts::dispatch(angular, JsInAngularTemplate::BlockPiece, f)
    } else {
        None
    };
    let value = format_once(|f| {
        if let Some(parts) = parts {
            write!(f, parts.format());
        } else {
            // Up to the `;` the declaration's `end` follows, the whitespace before it too: a line break that ends a line comment.
            // Its first line decides whether it breaks after the `=`, where Prettier sums its lines
            // (DIVERGENCES.md#angular-multiline-as-written-width)
            write!(
                f,
                text(&source[declaration.value.start as usize..end as usize - 1])
                    .without_expand_parent()
            );
        }
    });
    write!(
        f,
        group(&format_args!(
            "@let ",
            text(name),
            " =",
            group(&indent(&format_args!(soft_line_break_or_space(), value))),
            ";"
        ))
    );
    true
}

/// A comment the code ends in, which runs to its end: the host's next delimiter goes on a line of its own,
/// inside the quotes (apps/oxfmt/DIVERGENCES.md#js-in-angular-binding-comment-in-quotes).
fn write_comment<'a>(comment: Option<&'a str>, f: &mut HtmlishFormatter<'_, 'a>) {
    if let Some(comment) = comment {
        write!(f, [line_suffix(&format_args!(space(), text(comment))), expand_parent()]);
    }
}

/// An expression formatted, its pipes as JS writes them ([`encode`]), and its comment as written.
struct Parts<'a> {
    ir: Ir<'a>,
    comment: Option<&'a str>,
}

impl<'a> Parts<'a> {
    /// `expression` dispatched as `part`; `None` when it prints as written.
    fn dispatch(
        expression: &AngularExpression<'_>,
        part: JsInAngularTemplate,
        f: &HtmlishFormatter<'_, 'a>,
    ) -> Option<Self> {
        let source = f.context().tree().source();
        let comment = expression.comment.map(|comment| comment.slice(source));
        let pipes = !expression.pipes.is_empty();
        // A binding's value hugs the quotes only as a whole: not when pipes or a comment follow
        let part = match part {
            JsInAngularTemplate::Binding { tailwind_classes, alias }
                if pipes || comment.is_some() =>
            {
                // `None` for an alias: the caller's microsyntax path prints it after the pipes
                if alias.is_some() {
                    return None;
                }
                JsInAngularTemplate::AttributePiece { tailwind_classes }
            }
            part => part,
        };
        let code = if pipes || !expression.code.nested.is_empty() {
            let mut code = StringBuilder::new_in(f.allocator());
            encode(expression, source, &mut code)?;
            code.into_str()
        } else {
            expression.code.span.slice(source)
        };
        let ir = dispatch_piece(part, code, f)?;
        Some(Self { ir, comment })
    }

    fn format(self) -> impl Format<'a, HtmlishFormatContext<'a>> {
        format_once(move |f| self.write(f))
    }

    /// The code, then the comment it ends in.
    fn write(self, f: &mut HtmlishFormatter<'_, 'a>) {
        f.write_elements(self.ir);
        write_comment(self.comment, f);
    }
}

/// Writes `expression`'s code to `out` as TS reads it as Angular does (JS's `JsEmbeddedIn::pipes`):
/// a pipe `a | name: x : y` as `(a) | new (~"name")((x), (y))`, one below the root in the parens Angular needs (`(a | p).b`):
/// its name a string after a `~`, which Angular's code never holds (its lexer rejects one), so any word (`default`);
/// each argument in parens, read alone as Angular does (`x<y : z>(t)`, not a type's arguments; `foo, bar`, a sequence, rejected).
/// `None` where text other than whitespace (Angular's: `\t` to ` `, U+00A0), `|` and `:` is between its pieces, which this does not write.
fn encode(
    expression: &AngularExpression<'_>,
    source: &str,
    out: &mut StringBuilder<'_>,
) -> Option<()> {
    let gap = |start: u32, end: u32| {
        source[start as usize..end as usize]
            .chars()
            .all(|c| matches!(c, '\t'..=' ' | '\u{a0}' | '|' | ':'))
    };
    if expression.pipes.is_empty() {
        return encode_code(&expression.code, source, out);
    }
    out.push_ascii_byte(b'(');
    encode_code(&expression.code, source, out)?;
    out.push_ascii_byte(b')');
    let mut end = expression.code.span.end;
    for pipe in &expression.pipes {
        if !gap(end, pipe.name.start) {
            return None;
        }
        out.push_str(" | new (~\"");
        out.push_str(pipe.name.slice(source));
        out.push_str("\")(");
        end = pipe.name.end;
        for (i, argument) in pipe.arguments.iter().enumerate() {
            if !gap(end, argument.span.start) {
                return None;
            }
            if i > 0 {
                out.push_str(", ");
            }
            out.push_ascii_byte(b'(');
            encode_code(argument, source, out)?;
            out.push_ascii_byte(b')');
            end = argument.span.end;
        }
        out.push_ascii_byte(b')');
    }
    Some(())
}

/// Writes `code` to `out`, each pipe below its root as [`encode`] writes one.
fn encode_code(code: &AngularCode<'_>, source: &str, out: &mut StringBuilder<'_>) -> Option<()> {
    let mut at = code.span.start as usize;
    for AngularNestedPipe { span, parens, expression } in &code.nested {
        // A comment, which would comment out the code after it
        if expression.comment.is_some() {
            return None;
        }
        out.push_str(&source[at..span.start as usize]);
        // Its parens are part of its span, which TS needs too (`(a | p).b`); elsewhere TS reads it whole without them (`f(a | p)`)
        if *parens {
            out.push_ascii_byte(b'(');
            encode(expression, source, out)?;
            out.push_ascii_byte(b')');
        } else {
            encode(expression, source, out)?;
        }
        at = span.end as usize;
    }
    out.push_str(&source[at..code.span.end as usize]);
    Some(())
}
