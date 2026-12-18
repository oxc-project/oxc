//! Content written in another language, formatted by the session's dispatcher:
//! `<script>` and `<style>` bodies, `style` and event handler attribute values, and `{{ }}`.
//! A part the dispatcher does not format prints as written.

use std::any::Any;

use oxc_allocator::{ArenaVec, StringBuilder};
use oxc_diagnostics::OxcDiagnostic;
use oxc_formatter_core::{
    DispatchRequest, DispatchResponse, EmbeddedIr, Format, FormatElement, FormatOptions, InputKind,
    Preformatted, SourceRun,
    builders::{
        embedded_root, exact_line_breaks, expand_parent, group, soft_line_indent_or_space,
        soft_space_or_block_indent, space, text,
    },
    dispatch_fragment_ir, map_text_in_ir, spec, write,
};
use oxc_htmlish_parser::{Span, ast::NodeId};

use super::{
    HtmlishFormatter,
    attribute::{escape_quote, quote_str},
    format_ir, format_once,
    tag::closing_end_borrowed,
    text::dedent_string,
};
use crate::{context::HtmlishFormatContext, tree::Tree};

/// Parent→child context for CSS dispatched from a `style` attribute's value (css-in-html),
/// in every dialect (HTML, and the plain attributes of Vue and Angular).
///
/// The host translates it into CSS's `CssEmbeddedIn`.
pub struct CssInHtmlStyleAttribute;

/// Parent→child context for JS dispatched from an event handler attribute's value (js-in-html, `onclick="..."`),
/// in every dialect (HTML, and the plain attributes of Vue and Angular).
///
/// The host translates it into JS's `JsRoot::Program`, which lays out the value.
pub struct JsInHtmlEventHandler {
    /// The attribute is `'`-quoted (`prefers_single_quote`): strings print in `"`.
    pub single_quoted: bool,
}

/// The event handler attributes, sorted (Prettier's `@prettier/html-event-attributes` 0.0.2).
const EVENT_HANDLERS: [&str; 90] = [
    "onabort",
    "onafterprint",
    "onauxclick",
    "onbeforeinput",
    "onbeforematch",
    "onbeforeprint",
    "onbeforetoggle",
    "onbeforeunload",
    "onblur",
    "oncancel",
    "oncanplay",
    "oncanplaythrough",
    "onchange",
    "onclick",
    "onclose",
    "oncommand",
    "oncontextlost",
    "oncontextmenu",
    "oncontextrestored",
    "oncopy",
    "oncuechange",
    "oncut",
    "ondblclick",
    "ondrag",
    "ondragend",
    "ondragenter",
    "ondragleave",
    "ondragover",
    "ondragstart",
    "ondrop",
    "ondurationchange",
    "onemptied",
    "onended",
    "onerror",
    "onfocus",
    "onformdata",
    "onhashchange",
    "oninput",
    "oninvalid",
    "onkeydown",
    "onkeypress",
    "onkeyup",
    "onlanguagechange",
    "onload",
    "onloadeddata",
    "onloadedmetadata",
    "onloadstart",
    "onmessage",
    "onmessageerror",
    "onmousedown",
    "onmouseenter",
    "onmouseleave",
    "onmousemove",
    "onmouseout",
    "onmouseover",
    "onmouseup",
    "onoffline",
    "ononline",
    "onpagehide",
    "onpagereveal",
    "onpageshow",
    "onpageswap",
    "onpaste",
    "onpause",
    "onplay",
    "onplaying",
    "onpopstate",
    "onprogress",
    "onratechange",
    "onrejectionhandled",
    "onreset",
    "onresize",
    "onscroll",
    "onscrollend",
    "onsecuritypolicyviolation",
    "onseeked",
    "onseeking",
    "onselect",
    "onslotchange",
    "onstalled",
    "onstorage",
    "onsubmit",
    "onsuspend",
    "ontimeupdate",
    "ontoggle",
    "onunhandledrejection",
    "onunload",
    "onvolumechange",
    "onwaiting",
    "onwheel",
];

/// An event handler attribute (`onclick`), whose value is JS.
/// The name matches as written, as Prettier does (`onClick` stays as written).
pub fn is_event_handler(name: &str) -> bool {
    name.starts_with("on") && EVENT_HANDLERS.binary_search(&name).is_ok()
}

/// Writes an attribute's (unescaped) `value` formatted in `language`, quoted, the quote in it escaped (`&quot;`, `&apos;`);
/// `false` when the dispatcher leaves it as written.
/// The child lays the value out, as `parent_context` asks: this only quotes it,
/// in the quote [`laid_out_quote`] picks by what the child printed (formatting may add a quote, a template's `\x27`, or drop one, `{'a':1}`).
pub fn write_attribute_value<'a>(
    language: &str,
    parent_context: &dyn Any,
    value: &'a str,
    f: &mut HtmlishFormatter<'_, 'a>,
) -> bool {
    let Some(ir) = dispatch_value(language, parent_context, value, f) else {
        return false;
    };
    // `laid_out_quote`'s rule (`spec::preferred_quote`) on what the child printed
    let (ir, quote) = if prefers_single_quote(f) {
        let (mut single, mut double) = (0, 0);
        count_quotes(&ir, &mut single, &mut double);
        if single > double {
            // A JS child laid its strings out for `'` (`JsInHtmlEventHandler`): again for `"`, rare
            let again = parent_context
                .downcast_ref::<JsInHtmlEventHandler>()
                .filter(|handler| handler.single_quoted)
                .and_then(|_| {
                    let handler = JsInHtmlEventHandler { single_quoted: false };
                    dispatch_value(language, &handler, value, f)
                });
            (again.unwrap_or(ir), b'"')
        } else {
            (ir, b'\'')
        }
    } else {
        (ir, b'"')
    };
    write_quoted_in(quote_str(quote), &format_ir(escape_quote_in_ir(ir, quote, f)), f);
    true
}

/// Writes a value its child laid out, quoted, in a group.
pub fn write_quoted<'a>(
    content: &impl Format<'a, HtmlishFormatContext<'a>>,
    f: &mut HtmlishFormatter<'_, 'a>,
) {
    write_quoted_in("\"", content, f);
}

/// Writes a value laid out, in `quote`, in a group.
pub fn write_quoted_in<'a>(
    quote: &'static str,
    content: &impl Format<'a, HtmlishFormatContext<'a>>,
    f: &mut HtmlishFormatter<'_, 'a>,
) {
    write!(f, [text(quote), group(content), text(quote)]);
}

/// The quote a plain value prints in, the one in it escaped (`attribute::escape_quote`):
/// the preferred one ([`prefers_single_quote`], else `"`) unless it holds more of it than of the other, as Prettier picks.
pub fn plain_quote(value: &str, f: &HtmlishFormatter<'_, '_>) -> u8 {
    spec::preferred_quote(value, if prefers_single_quote(f) { b'\'' } else { b'"' })
}

/// The quote a value this crate lays out prints in (a class list, `srcset`, a formatted `style` / `on*`):
/// a plain value's ([`plain_quote`]) under [`prefers_single_quote`], one rule for every value;
/// `"` elsewhere, as Prettier prints a value it formats (`style="font-family: &quot;Foo&quot;"`).
pub fn laid_out_quote(value: &str, f: &HtmlishFormatter<'_, '_>) -> u8 {
    if prefers_single_quote(f) { plain_quote(value, f) } else { b'"' }
}

/// An attribute value this crate writes prefers `'` in an Astro template JS lays out under `jsxSingleQuote` (`compressHTML: jsx`),
/// as JS writes the rest of the template's; `"`, HTML's, elsewhere (apps/oxfmt/DIVERGENCES.md#astro-html-mode-jsx-single-quote).
pub fn prefers_single_quote(f: &HtmlishFormatter<'_, '_>) -> bool {
    f.options().jsx_single_quote && f.context().tree().rules().jsx_template
}

/// An attribute's (unescaped) `value` formatted in `language`, for `"` quotes: every `"` as `&quot;`;
/// `None` when the dispatcher leaves it as written,
/// or it holds a character reference (apps/oxfmt/DIVERGENCES.md#character-reference-in-code-as-written).
pub fn dispatch_attribute_value<'a>(
    language: &str,
    parent_context: &dyn Any,
    value: &'a str,
    f: &HtmlishFormatter<'_, 'a>,
) -> Option<ArenaVec<'a, FormatElement<'a>>> {
    dispatch_value(language, parent_context, value, f).map(|ir| escape_quote_in_ir(ir, b'"', f))
}

/// An attribute's (unescaped) `value` formatted in `language`, its quotes as printed ([`dispatch_attribute_value`]).
fn dispatch_value<'a>(
    language: &str,
    parent_context: &dyn Any,
    value: &'a str,
    f: &HtmlishFormatter<'_, 'a>,
) -> Option<ArenaVec<'a, FormatElement<'a>>> {
    if holds_character_reference(value) {
        return None;
    }
    dispatch_fragment_ir(f, language, value, Some(parent_context))
}

/// Counts the quotes the printer prints of `ir` into `single` and `double`:
/// a `BestFitting` by its first variant, its variants laying out the same content.
fn count_quotes(ir: &[FormatElement<'_>], single: &mut usize, double: &mut usize) {
    for element in ir {
        match element {
            FormatElement::Text { text, .. } | FormatElement::Token { text } => {
                for byte in text.as_str().bytes() {
                    match byte {
                        b'\'' => *single += 1,
                        b'"' => *double += 1,
                        _ => {}
                    }
                }
            }
            FormatElement::BestFitting(best_fitting) => {
                if let Some(first) = best_fitting.variants().first() {
                    count_quotes(first, single, double);
                }
            }
            FormatElement::Interned(interned) => count_quotes(interned, single, double),
            _ => {}
        }
    }
}

/// `ir` with every `quote` in its texts escaped, for a value printed in it.
fn escape_quote_in_ir<'a>(
    ir: ArenaVec<'a, FormatElement<'a>>,
    quote: u8,
    f: &HtmlishFormatter<'_, 'a>,
) -> ArenaVec<'a, FormatElement<'a>> {
    let indent_width = f.options().indent_width();
    map_text_in_ir(ir, f.allocator(), &mut |text, _, out| {
        if !text.contains(char::from(quote)) {
            return false;
        }
        out.push(FormatElement::text(escape_quote(text, quote, f), indent_width));
        true
    })
}

/// `value` holds a character reference (`&amp;`, `&#38;`), which HTML decodes before the code is read:
/// formatted as code, `&amp;` would print `& amp;`.
/// A legacy name without its `;` (`a&&copy`) is missed: only HTML's table of names tells one apart.
fn holds_character_reference(value: &str) -> bool {
    value.split('&').skip(1).any(|rest| {
        let name = rest.bytes().take_while(u8::is_ascii_alphanumeric).count();
        rest.starts_with('#') || (name > 0 && rest.as_bytes().get(name) == Some(&b';'))
    })
}

/// The body of `<script>` / `<style>` element `id` formatted in its language, written once;
/// `None` when it has none or the dispatcher leaves it as written.
pub fn embedded_content<'a>(
    t: &'a Tree<'a>,
    id: NodeId,
    value: &'a str,
    f: &HtmlishFormatter<'_, 'a>,
) -> Option<impl Format<'a, HtmlishFormatContext<'a>> + use<'a>> {
    let language = content_language(t, id)?;
    // A Markdown body starts at the line after the tag, dedented: Markdown reads indentation as structure
    // (an indented line is a code block), so its text goes from its column 0, as Prettier passes it.
    // That column is where the body prints, which `embedded_root` below tells the printer
    let dedented = language == "markdown";
    let value = if dedented {
        let value = value
            .find('\n')
            .filter(|&lf| value[..lf].trim_ascii().is_empty())
            .map_or(value, |lf| &value[lf + 1..]);
        dedent_string(value, f)
    } else {
        value
    };
    // An HTML body reads the parent's placeholders as this part does (html-in-js's `${}` in a `<script type="text/html">`);
    // a Markdown body's HTML fences do not: a known limit, three embeddings deep
    let embedded_in =
        f.context().embedded_in().filter(|e| language == "html" && e.placeholder.is_some());
    let context = embedded_in.as_ref().map(|e| e as &dyn Any);
    let ir = dispatch_fragment_ir(f, language, value, context)?;
    let ir = format_ir(if t.tag(id) == "script" { escape_script_end(ir, value, f) } else { ir });
    // The body is dedented above, so the newlines in its texts resume where it prints (a `prettier-ignore`d table)
    Some(format_once(move |f| {
        if dedented {
            write!(f, embedded_root(&ir));
        } else {
            write!(f, ir);
        }
    }))
}

/// The first `</script` ends a `<script>` body, so the source `body` holds none:
/// one in the formatted body is the formatting's own (a template literal's re-cooked part, e.g. html-in-js),
/// printed as `<\/script`, where `\/` means `/` (in a JS string or template, and in JSON).
/// Its letters (in any case) are in the source body then, or an escape the template cooks spells them (`\x73`):
/// a body with neither needs no walk over the IR.
///
/// A nested HTML part prints its end tags as one text (`tag.rs`), so none is split across texts.
/// A JSX closing tag is (`</ script>` prints `</script>`), left as is: rare, and JSX has no escape for it.
fn escape_script_end<'a>(
    ir: ArenaVec<'a, FormatElement<'a>>,
    body: &str,
    f: &HtmlishFormatter<'_, 'a>,
) -> ArenaVec<'a, FormatElement<'a>> {
    let source = body.as_bytes();
    let spells_script = memchr::memchr(b'\\', source).is_some()
        || memchr::memchr2_iter(b's', b'S', source).any(|i| {
            source.get(i + 1..i + 6).is_some_and(|rest| rest.eq_ignore_ascii_case(b"cript"))
        });
    if !spells_script {
        return ir;
    }

    let allocator = f.allocator();
    let indent_width = f.options().indent_width();
    map_text_in_ir(ir, allocator, &mut |text, _, out| {
        let bytes = text.as_bytes();
        let is_script_end = |i: usize| {
            bytes.get(i + 1..i + 8).is_some_and(|tag| tag.eq_ignore_ascii_case(b"/script"))
                && !bytes.get(i + 8).is_some_and(|&b| b.is_ascii_alphanumeric() || b == b'_')
        };
        // Searched by `<`, which most texts lack: a `"</"` pattern builds a searcher per text
        let mut ends = text.match_indices('<').filter(|&(i, _)| is_script_end(i)).peekable();
        if ends.peek().is_none() {
            return false;
        }
        let mut escaped = StringBuilder::new_in(allocator);
        let mut run_start = 0;
        for (i, _) in ends {
            escaped.push_str(&text[run_start..i]);
            escaped.push_str("<\\/");
            run_start = i + 2;
        }
        escaped.push_str(&text[run_start..]);
        out.push(FormatElement::text(escaped.into_str(), indent_width));
        true
    })
}

/// The language of the body of `<script>` / `<style>` element `id`, or of a Vue block that is no markup,
/// a name the dispatcher resolves; `None` for none (`<script src>` but where `DialectRules::reads_script_src_body`, a template type, `<docs>`).
pub fn content_language<'a>(t: &'a Tree<'a>, id: NodeId) -> Option<&'a str> {
    let script = match t.tag(id) {
        "style" => return Some(t.lang(id).unwrap_or("css")),
        "script" => true,
        _ if t.is_non_html_sfc_block(id) => false,
        _ => return None,
    };
    // Svelte's compiler reads every root script in the component's one language, the first `lang` found deciding (`SvelteRoot::typescript`):
    // a `<script module>` without one beside a `<script lang="ts">` is TS too
    if script
        && t.is_svelte_root_block(id)
        && matches!(t.lang(id), None | Some("ts" | "js" | "typescript" | "javascript"))
    {
        return Some(t.svelte_script_language());
    }
    let src = t.attribute_value(id, "src").is_some();
    let language = match (t.lang(id), t.attribute_value(id, "type")) {
        (Some(lang), _) => Some(lang),
        (None, Some(kind)) => script_type_language(kind),
        (None, None) => script.then_some("js"),
    };
    if script && language == Some("js") {
        return (!src || t.rules().reads_script_src_body).then_some(t.rules().js_script_language);
    }
    if src { None } else { language }
}

/// The language a `<script type>` names.
fn script_type_language(kind: &str) -> Option<&str> {
    Some(match kind {
        "module" | "text/javascript" | "application/javascript" => "js",
        "text/babel" | "text/jsx" => "jsx",
        "application/x-typescript" => "ts",
        "text/markdown" => "markdown",
        "text/html" => "html",
        "text/x-handlebars-template" => "handlebars",
        _ if kind.ends_with("json")
            || kind.ends_with("importmap")
            || kind == "speculationrules" =>
        {
            "json"
        }
        _ => return None,
    })
}

/// Writes `{{ }}`'s expression between its markers: `formatted` by its language, or as written (as Prettier does).
pub fn write_interpolation<'a>(
    t: &Tree<'_>,
    id: NodeId,
    expression: &'a str,
    formatted: Option<&dyn Format<'a, HtmlishFormatContext<'a>>>,
    f: &mut HtmlishFormatter<'_, 'a>,
) {
    // The next sibling prints the `}}` right after this
    let borrowed = closing_end_borrowed(t, id);
    if let Some(formatted) = formatted {
        if borrowed {
            write!(f, [soft_line_indent_or_space(&formatted), space()]);
        } else {
            // A group of its own: the separator after it breaking does not break it (apps/oxfmt/DIVERGENCES.md#interpolation-own-group)
            write!(f, group(&soft_space_or_block_indent(&formatted)));
        }
        return;
    }
    // Whitespace only prints nothing (`{{}}`)
    if expression.trim_ascii().is_empty() {
        return;
    }
    // A trailing line break prints at the indentation: the next line's `}}` lines up with the `{{`
    let Some(lf) =
        expression.rfind('\n').filter(|&lf| expression[lf + 1..].trim_ascii().is_empty())
    else {
        // One trailing space before a borrowed `}}` prints as a separator's, which the line break before it drops.
        // More stay text, the printer's space being one: as written, at the line's end when a line break follows
        match expression.strip_suffix(' ') {
            Some(content) if borrowed && !content.ends_with(' ') => {
                write!(f, [text(content), space()]);
            }
            _ => write!(f, text(expression)),
        }
        return;
    };
    let content = expression[..lf].trim_end_matches('\n');
    write!(f, text(content));
    // A borrowed `}}`'s line break, the one between the siblings, prints nothing after these
    write!(f, exact_line_breaks(lf - content.len() + 1));
    if borrowed {
        write!(f, expand_parent());
    }
}

/// Dispatches `text` in `language`, Astro's or Svelte's JS (the host's own language: formatted under `embeddedLanguageFormatting: off` too),
/// its markup in `preformatted` ([`JsText`](super::astro::JsText)); `Ok(None)` with no dispatcher.
/// `Err` where JS cannot parse it, its labels mapped to the file through `runs` (htmlish's AGENTS.md "Embedded languages", rule 2).
pub(super) fn dispatch_js<'a>(
    language: &'static str,
    text: &'a str,
    part: Option<&dyn std::any::Any>,
    preformatted: Option<Preformatted<'a>>,
    runs: &[SourceRun],
    f: &HtmlishFormatter<'_, 'a>,
) -> Result<Option<ArenaVec<'a, FormatElement<'a>>>, OxcDiagnostic> {
    let request = DispatchRequest {
        language,
        text,
        input_kind: InputKind::Fragment,
        parent_context: part,
        preformatted,
        host_language: true,
    };
    match f.session().dispatch(request) {
        Ok(DispatchResponse::Formatted(EmbeddedIr { ir })) => Ok(Some(ir)),
        Ok(DispatchResponse::SyntaxError(mut err)) => {
            for label in &mut err.labels {
                label.set_span_offset(SourceRun::nearest_source(runs, label.offset()));
            }
            Err(err)
        }
        Ok(DispatchResponse::PreserveOriginal) | Err(_) => Ok(None),
    }
}

/// `span` of the source at `at` in a text dispatched to JS: a run copied from it, or a point where a node starts or ends in both (empty).
pub(super) fn source_run(at: usize, span: Span) -> SourceRun {
    SourceRun {
        at: u32::try_from(at).unwrap_or(u32::MAX),
        src: span.start,
        len: span.end - span.start,
    }
}
