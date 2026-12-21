//! JS↔other language pair specific dispatch context types
//! (host-delegated services travel as `SessionServices` on the `FormatSession` instead).
//!
//! With JS as the parent, JS picks the child language and passes the pair's own data.
//! With JS as the child of a parent that cannot pick (a Markdown code block, a template language),
//! the host translates the parent's fact about itself into the pair's data ([`JsRoot`], [`JsEmbeddedIn`]).
//!
//! NOTE: These live here permanently, NOT in other formatter crate:
//! the consumer is this crate's `embed/*.rs`, and `oxc_formatter` must never depend on language crates.
//! What every pair shares (the Tailwind class scope) travels on the `FormatSession` in `oxc_formatter_core` instead.

use oxc_formatter_core::Placeholder;

use crate::QuoteStyle;

/// Parent→child parse-mode context for CSS dispatched from a JS template literal (css-in-js).
///
/// Requests SCSS grammar + `${}` placeholder markers + top-level declarations.
/// Travels as `DispatchRequest::parent_context`;
/// its ABSENCE means the child parses as a plain standalone stylesheet
/// (e.g. a JSDoc fence routed through the dispatcher).
pub struct CssInJsTemplate;

impl CssInJsTemplate {
    /// The marker for the `N`th `${}`, `` `oxfmt_css_N` ``, which the host hands the child with the request:
    /// backtick-delimited, as oxc-css-parser reads a placeholder (a backtick is invalid SCSS, so the marker is out-of-band;
    /// Prettier's is `@prettier-placeholder-N`).
    pub const PLACEHOLDER: Placeholder<'static> =
        Placeholder { prefix: "`oxfmt_css_", suffix: "`" };
}

/// Parent→child context for Markdown dispatched from a JS template literal (markdown-in-js).
///
/// The child prints its code fences with `~` instead of backticks,
/// which would need escaping in the template.
pub struct MarkdownInJsTemplate;

/// An html-in-js placeholder ([`oxc_formatter_core::Placeholder`]) is `oxfmt_html_{depth}_{index}_`,
/// `depth` the session's dispatch depth: an html-in-js nested in this one (in its `<script>`) is deeper,
/// so neither takes the other's placeholders, and the same input always gets the same placeholders.
/// A name in every child (a tag's, an attribute's, JS's, CSS's), lowercase as CSS prints a property name.
pub const HTML_PLACEHOLDER_PREFIX: &str = "oxfmt_html_";
pub const HTML_PLACEHOLDER_SUFFIX: &str = "_";

/// `name` is an html-in-js placeholder, of any depth.
/// One in a `<script>` stands in for an expression of any precedence (`f((${a + b}) / 2)`),
/// so the parens around it in the source stay.
pub fn is_html_placeholder(name: &str) -> bool {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    name.strip_circumfix(HTML_PLACEHOLDER_PREFIX, HTML_PLACEHOLDER_SUFFIX)
        .and_then(|id| id.split_once('_'))
        .is_some_and(|(depth, index)| digits(depth) && digits(index))
}

/// Parent→child context for HTML/Angular dispatched from a JS template literal (html-in-js).
pub struct HtmlInJsTemplate {
    /// The backticks hug the content (no whitespace on both ends, whitespace sensitivity not `ignore`):
    /// the child indents its content when more than one node prints at the root.
    pub indent_multiple_roots: bool,
}

impl HtmlInJsTemplate {
    /// The prefix of the placeholder standing in for a `${}` expression,
    /// and the test for a whole one, which the host hands the child with the request.
    pub const PLACEHOLDER: (&'static str, fn(&str) -> bool) =
        (HTML_PLACEHOLDER_PREFIX, is_html_placeholder);
}

/// What an embedded JS/TS part is parsed as, and how its kind prints (see [`crate::format_to_ir`]).
///
/// The JS formatter knows nothing about the host's vocabulary; each variant names its use as an example.
#[derive(Clone, Copy, Debug)]
pub enum JsRoot {
    /// Statements (a `<script>`'s, a Markdown code block's, an event handler attribute's).
    Program { semicolons: ProgramSemicolons, layout: ProgramLayout },
    /// An expression (Vue `{{ a }}`, `:a="b"`).
    Expression(ExpressionRoot),
    /// Function params in a binding position (Vue `v-slot`, `v-for` left, Svelte's `{#snippet f(…)}`), in a group.
    FunctionParams { parens: ParamsParens },
    /// Type parameters without their angle brackets (Vue `<script generic>`), on their own lines when they break.
    TypeParameters,
    /// What is between a JSX expression container's braces when it holds no expression, only comments (Astro's `{/* c */}`),
    /// laid out as JSX lays out an empty container's.
    EmptyJsxContainer,
}

/// Where [`JsRoot::FunctionParams`] print parens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParamsParens {
    /// None, the host's delimiters around them (Vue `v-slot`: `#default="{ item }"`).
    Never,
    /// Around more than one, or a rest element (Vue `v-for` left: `(item, index)`).
    WhenMany,
    /// The code's own, laid out as a function's: a lone pattern hugged, comments in empty parens, a trailing comma by `trailingComma`
    /// (Svelte's `{#snippet f(…)}`, its code from `(` to `)`).
    Function,
}

/// How a program's top-level statements end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgramSemicolons {
    /// As `semi` says (a `<script>`).
    AsOptions,
    /// A lone JSX expression statement prints without its `;` (a Markdown code block shows a JSX snippet).
    LoneJsxOmitted,
    /// A lone expression statement prints without its `;` (an event handler attribute).
    LoneExpressionOmitted,
    /// A lone variable declaration prints without its `;` (Svelte's `{let a = 1}`, which its tag ends).
    LoneDeclarationOmitted,
    /// `;` tells statements from an expression: the host reads code holding one as statements,
    /// other code as an expression it calls or evaluates (Vue's `@click`).
    ///
    /// Under `semi: false`, `;` still ends each top-level statement but the last, and a lone one, an expression's too:
    /// without it, the host reads the code otherwise
    /// (Vue calls `foo`, where `foo;` runs nothing; vue-tsc types `a = 1`'s value, where `a = 1;` has none).
    MarksStatements,
}

/// How a program's statements lay out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgramLayout {
    /// No wrapper; the host lays them out (a `<script>`'s block).
    Bare,
    /// On their own lines when they break, in a group the host puts its delimiters around (an attribute's value).
    Indented,
}

/// How an expression prints.
///
/// Each field but `layout` is one fact of the host, independent of the others:
/// where it ends the code, what it puts around it, how it reads it.
/// Any combination is one a host can have; a host's use only names its own.
#[derive(Clone, Copy, Debug)]
pub struct ExpressionRoot {
    pub layout: ExpressionLayout,
    /// The expression holds Tailwind classes (Vue `:class`): its strings sort as in a JSX `className`.
    pub tailwind_classes: bool,
    /// The host ends the code at the first `}}` (Vue's `{{ }}`): an object that would print one prints in parens,
    /// before a template literal substitution's `}` and, under `bracketSpacing: false`, an object's
    /// (but for the known gap, `crates/oxc_formatter/AGENTS.md` "js-in-xxx").
    pub ends_at_double_brace: bool,
    /// The root starts a statement: the host reads code holding a `;` as statements (Vue's `@click`), and its bodies may print one.
    /// A leading `{`, `function`, `class` or `let[` (an object pattern's assignment too) prints in parens, as in an expression statement.
    pub reads_as_statements: bool,
    /// How the host reads a top-level sequence (`a, b`).
    pub sequence: HostSequence,
    /// The host reads the code as a JSX container's or spread's expression (Astro's or Svelte's `{a}`, `a={b}`, `{...a}`, `{#if a}`),
    /// whatever its layout: what JSX parens there prints in parens (`{(a = b)}`).
    pub in_jsx_braces: bool,
    /// The host reads a `/` after the `{` before the code, whitespace between too, as its own (Svelte's block closing tag, `{/if}`):
    /// a regular expression starting the code with no comment before it prints in parens (`{(/a/).source}`),
    /// as a leading `{` does in a statement.
    pub regex_start_in_parens: bool,
    /// The last `host_suffix` bytes of the text are the host's, not code (an Angular alias, ` as x`):
    /// they print as written right after the root, inside its layout (`{⏎  a: 1,⏎} as x` when it hugs),
    /// and the other fields' "after the code" is after them. Left as written when the code ends in a line comment.
    pub host_suffix: usize,
}

/// How a host reads an expression root's top-level sequence (`a, b`, [`ExpressionRoot::sequence`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostSequence {
    /// As the code reads it, one value: it prints in parens as anywhere,
    /// but as written where the host inlines the code, which reads more values there ([`JsEmbeddedIn::inlines_code`]).
    Code,
    /// One value in the host's parens (Vue's `v-if`, an event handler's `$event => (…)`): it prints in parens as anywhere.
    InHostParens,
    /// The host's values (Svelte's `bind:value={get, set}`, a getter and a setter): in no parens, the host's delimiters around it.
    Values,
}

/// The layout an expression prints in, inside its host's delimiters.
#[derive(Clone, Copy, Debug)]
pub enum ExpressionLayout {
    /// No wrapper; the host lays it out (Vue's `{{ }}`).
    Bare,
    /// In a group.
    Group,
    /// An object or an array (a string or a template literal too, with `literals`) hugs the delimiters, in a group;
    /// another expression goes on its own indented lines when it breaks.
    Hug { literals: bool },
    /// As a JSX expression container's content between its braces (Astro's `{a}` and `a={b}`):
    /// an expression the container inlines (a call, an arrow, an object, a template literal, ...;
    /// a conditional or a binary too, in a `child`'s) hugs them, in a group, unless a comment leads or trails it;
    /// another goes on its own indented lines when it breaks.
    JsxContainer { child: bool },
    /// As a JSX spread attribute's argument, after its `...` (Astro's `{...a}`): in a group, in parens where JSX's is
    /// (a conditional, a binary, `as`: `{...(a ? b : c)}`).
    JsxSpread,
}

/// What an embedded JS/TS part is embedded in: what its host does with the code.
///
/// For the rules that keep what the host reads of it (see [`crate::format_to_ir`]).
/// The default neither quotes the code nor inlines it (a `<script>`, a Markdown code block).
#[derive(Clone, Copy, Debug, Default)]
pub struct JsEmbeddedIn {
    /// The code is an HTML attribute's value, quoted in this: strings print in the other quote, whatever they hold.
    pub html_attribute_quote: Option<QuoteStyle>,
    /// The host puts the code in its output as written (Vue makes a render function around it):
    /// a line comment the code ends in must be closed by a line break,
    /// and a top-level sequence (`a, b`), which there reads as more than one value, is left as written
    /// (but in parens, the source's or the host's: [`HostSequence::InHostParens`]).
    pub inlines_code: bool,
    /// The host reads the code with a parser of its own, for a subset of JS (Angular's expressions):
    /// code holding syntax outside it, which the host reads otherwise or not at all, is left as written (`delete(x)` calls `delete`, `/* a */` is a regex),
    /// and no trailing comma prints in a call's arguments or an arrow's params, which it rejects (`f(a,)`).
    /// Its grammar has pipes: set with [`Self::pipes`].
    pub template_expressions_only: bool,
    /// The host reads a pipe (Angular's `a | name: x : y`), which the code holds as `(a) | new (~"name")((x), (y))`
    /// (`~`, which the host's code never holds, tells it from a `|` the code holds as written):
    /// it prints as the host writes it, the left side in no parens of its precedence (`a && b | p`), see `print/embedded/host_pipe.rs`.
    pub pipes: bool,
    /// The host lays out the markup around the code as HTML, not as JSX (Astro's `html` / `none`, as `prettier-plugin-astro` prints them):
    /// a hole of its markup (`format_to_ir`'s `preformatted`) hugs the code around it, in no parens when it breaks (`=> <li>…</li>`, `&& <b>…</b>`), as HTML has none.
    pub markup_as_html: bool,
    /// The JSX elements in the code are the host's markup (Astro's `jsx`), which it reads so.
    pub jsx_markup: Option<JsxMarkup>,
    /// An attribute whose value holds Tailwind classes in the host's language when it is an expression, besides `class`, `className` and the listed ones,
    /// by name as written (Astro's `class:list={…}`; a namespaced name matches by its whole, as a listed one does).
    pub tailwind_bound_attribute: Option<&'static str>,
}

/// How a host reads its markup written as the code's JSX ([`JsEmbeddedIn::jsx_markup`]).
#[derive(Debug, Clone, Copy)]
pub struct JsxMarkup {
    /// The name of an element that is the host's markup children (Astro's template, an expression's roots):
    /// laid out as an element's children, it prints no tags of its own.
    pub children: &'static str,
    /// The elements whose direct text the host reads as written, by name (Astro's components, whose slot text its compiler compacts not:
    /// withastro/compiler-rs#216): their children keep the line break or none between a text and another child, as `<fbt>`'s do,
    /// and their edges as written.
    pub reads_raw_text: fn(&str) -> bool,
    /// The elements whose attribute strings the host reads as JS strings (their escapes, no character reference), by name
    /// (Astro's components, whose props its compiler puts in an object): such a value prints as written, in the JSX quote it holds none of,
    /// and its Tailwind classes sort only where it holds no `\`, an escape the sort could move.
    pub js_string_attributes: fn(&str) -> bool,
}
