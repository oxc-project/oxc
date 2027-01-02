//! The `FormatDispatcher` assembly shared by every build, routed by [`route_embedded`].
//!
//! Each language maps to a Rust formatter where available;
//! the [`PrettierLanguage`] set goes to the napi-only Prettier Doc→IR channel ([`super::prettier_doc`]) when one is supplied,
//! and is deliberately preserved as-is otherwise (pure Rust build); everything else stays as-is in every build.

use std::sync::{Arc, OnceLock};

use tracing::{debug, debug_span};

use oxc_formatter::{
    CssInJsTemplate, ExpressionLayout, ExpressionRoot, HostSequence, HtmlInJsTemplate,
    JsEmbeddedIn, JsFormatOptions, JsRoot, JsxMarkup, MarkdownInJsTemplate, ParamsParens,
    ProgramLayout, ProgramSemicolons, QuoteStyle,
};
use oxc_formatter_core::{
    DispatchRequest, DispatchResponse, EmbeddedError, EmbeddedIr, FormatDispatcher, FormatSession,
};
use oxc_formatter_core::{FormatOptions, PrinterOptions};
use oxc_formatter_css::{CssEmbeddedIn, CssFormatOptions, CssVariant};
use oxc_formatter_graphql::GraphqlFormatOptions;
use oxc_formatter_htmlish::{
    AstroExpressionPosition, CssInHtmlStyleAttribute, HtmlishEmbeddedIn, HtmlishFormatOptions,
    HtmlishVariant, JsAsModule, JsInAngularTemplate, JsInAstroExpression, JsInHtmlEventHandler,
    JsInSvelte, JsInVueTemplate,
};
use oxc_formatter_json::{JsonFormatOptions, JsonVariant};
use oxc_formatter_markdown::{JsInMdx, MarkdownFormatOptions, XxxInMarkdownCodeBlock};
use oxc_formatter_toml::TomlFormatOptions;
use oxc_formatter_yaml::YamlFormatOptions;

use super::jsdoc_fence::XxxInJsdocFence;
use crate::core::{
    language::{Route, route_embedded},
    options::{
        ValidatedOptions, to_oxc_formatter, to_oxc_formatter_css, to_oxc_formatter_graphql,
        to_oxc_formatter_htmlish, to_oxc_formatter_json, to_oxc_formatter_markdown,
        to_oxc_formatter_toml, to_oxc_formatter_yaml,
    },
    oxfmtrc::FormatConfig,
    support::{NativeLanguage, PrettierLanguage},
};

/// Per-root context shared by every embedded service (dispatcher, string embedder, Tailwind sorter):
/// the host file's resolved config plus lazily-mapped per-language options.
///
/// Language options are NOT built up front: an embed-free file pays only for empty cells,
/// and a host where every language is embeddable (Markdown-scale) maps exactly the languages that actually appear,
/// once each (`OnceLock` memoizes and is safe under the rayon-parallel format runs).
pub struct ResolvedDispatchConfig {
    /// Resolved config of the HOST file (its overrides / editorconfig applied).
    /// Embedded children inherit it, mirroring Prettier's `textToDoc` (parent-options spread);
    /// never a re-resolution for a virtual path.
    config: Arc<FormatConfig>,
    /// The config-resolution gate's artifacts (`options::validate`), shared with the resolver's cache.
    /// Holding them pre-validated is what lets the per-language mappers be infallible.
    /// `sort_imports` is for JS children too: a Markdown code block is a whole program,
    /// sorted like the host's own imports (and a Vue `<script>`'s).
    validated: Arc<ValidatedOptions>,
    js: OnceLock<JsFormatOptions>,
    /// [`Self::js`] without `sort_imports`, for a part that is no block's program (an attribute's value, an interpolation),
    /// which holds no import.
    js_fragment: OnceLock<JsFormatOptions>,
    graphql: OnceLock<GraphqlFormatOptions>,
    /// One cell per [`CssVariant`]: JSDoc fences dispatch css/scss/less as-is, while css-in-js always uses Scss.
    css: [OnceLock<CssFormatOptions>; 3],
    yaml: OnceLock<YamlFormatOptions>,
    /// One cell per [`JsonVariant`].
    json: [OnceLock<JsonFormatOptions>; 4],
    markdown: OnceLock<MarkdownFormatOptions>,
    toml: OnceLock<TomlFormatOptions>,
    htmlish: OnceLock<HtmlishFormatOptions>,
    /// The options handed to Prettier; see [`PrettierOptions`].
    #[cfg(feature = "napi")]
    prettier: PrettierOptions,
}

/// The lazily-built options JSON handed to Prettier (+ plugins),
/// consumed by the Doc→IR path and the Tailwind sorter.
/// `path` is an ingredient, not a sibling datum: it becomes the JSON's `filepath` at last
/// (see [`crate::core::options::build_prettier_options`]).
///
/// NOTE: The late merge is load-bearing: the JSON must derive from the RESOLVED per-file config
/// (a pre-built Value loses overrides, #18246), and `path` is the one per-file ingredient,
/// keeping it out of the config is what keeps the config shareable across files.
/// Lazy so an embed-free file never builds the JSON at all.
#[cfg(feature = "napi")]
#[derive(Default)]
struct PrettierOptions {
    path: std::path::PathBuf,
    options: OnceLock<serde_json::Value>,
}

impl ResolvedDispatchConfig {
    /// Private so [`Self::for_root`] stays the only construction recipe.
    fn new(config: Arc<FormatConfig>, validated: Arc<ValidatedOptions>) -> Self {
        Self {
            config,
            validated,
            js: OnceLock::new(),
            js_fragment: OnceLock::new(),
            graphql: OnceLock::new(),
            css: [OnceLock::new(), OnceLock::new(), OnceLock::new()],
            yaml: OnceLock::new(),
            json: [OnceLock::new(), OnceLock::new(), OnceLock::new(), OnceLock::new()],
            markdown: OnceLock::new(),
            toml: OnceLock::new(),
            htmlish: OnceLock::new(),
            #[cfg(feature = "napi")]
            prettier: PrettierOptions::default(),
        }
    }

    /// The one construction recipe for a root formatter run at `path`:
    /// [`Self::new`] plus the napi-only path recording
    /// (the pure build has no JS-side consumers, so `path` goes unused there).
    /// `validated` is the config-resolution gate's artifacts (`options::validate`),
    /// carried from resolution so they never get re-derived (or re-fail) here.
    pub fn for_root(
        config: Arc<FormatConfig>,
        validated: Arc<ValidatedOptions>,
        path: &std::path::Path,
    ) -> Arc<Self> {
        let dispatch_config = Self::new(config, validated);
        #[cfg(feature = "napi")]
        let dispatch_config = dispatch_config.with_path(path.to_path_buf());
        #[cfg(not(feature = "napi"))]
        let _ = path;
        Arc::new(dispatch_config)
    }

    /// The single off-predicate: both build's `services::for_root` definitions consult it
    /// (the session's off flag, the fallback and the string embedder),
    /// so the off-semantics can never diverge between channels or builds.
    pub fn is_embedded_formatting_enabled(&self) -> bool {
        self.config.is_embedded_formatting_enabled()
    }

    pub fn js_options(&self) -> JsFormatOptions {
        self.js
            .get_or_init(|| {
                to_oxc_formatter(
                    &self.config,
                    self.validated.core,
                    self.validated.sort_imports.clone(),
                )
            })
            .clone()
    }

    /// Cloned once per fragment, so the import sorting options are left out:
    /// a fragment has no import, and they are the costly part to clone.
    pub fn js_fragment_options(&self) -> JsFormatOptions {
        self.js_fragment
            .get_or_init(|| to_oxc_formatter(&self.config, self.validated.core, None))
            .clone()
    }

    pub fn graphql_options(&self) -> GraphqlFormatOptions {
        *self.graphql.get_or_init(|| to_oxc_formatter_graphql(&self.config, self.validated.core))
    }

    pub fn css_options(&self, variant: CssVariant) -> CssFormatOptions {
        let cell = match variant {
            CssVariant::Css => &self.css[0],
            CssVariant::Scss => &self.css[1],
            CssVariant::Less => &self.css[2],
        };
        *cell.get_or_init(|| to_oxc_formatter_css(&self.config, self.validated.core, variant))
    }

    pub fn yaml_options(&self) -> YamlFormatOptions {
        *self.yaml.get_or_init(|| to_oxc_formatter_yaml(&self.config, self.validated.core))
    }

    pub fn json_options(&self, variant: JsonVariant) -> JsonFormatOptions {
        let cell = match variant {
            JsonVariant::Json => &self.json[0],
            JsonVariant::Jsonc => &self.json[1],
            JsonVariant::Json5 => &self.json[2],
            JsonVariant::JsonStringify => &self.json[3],
        };
        *cell.get_or_init(|| to_oxc_formatter_json(&self.config, self.validated.core, variant))
    }

    pub fn markdown_options(&self) -> MarkdownFormatOptions {
        *self.markdown.get_or_init(|| to_oxc_formatter_markdown(&self.config, self.validated.core))
    }

    pub fn toml_options(&self) -> TomlFormatOptions {
        *self.toml.get_or_init(|| to_oxc_formatter_toml(&self.config, self.validated.core))
    }

    pub fn htmlish_options(&self, variant: HtmlishVariant) -> HtmlishFormatOptions {
        let options =
            self.htmlish.get_or_init(|| to_oxc_formatter_htmlish(&self.config, &self.validated));
        HtmlishFormatOptions { variant, ..options.clone() }
    }

    /// Printer options from the shared resolved core bundle;
    /// the fence adapter ([`super::jsdoc_fence`]) derives its per-fence options from these
    /// (width overridden to the fence's effective width).
    pub fn print_options(&self) -> PrinterOptions {
        self.validated.core.as_print_options()
    }
}

/// Napi-only methods: the [`PrettierOptions`] accessors and the Tailwind predicate.
#[cfg(feature = "napi")]
impl ResolvedDispatchConfig {
    /// Sets the host file path for `filepath` injection into [`Self::prettier_options`];
    /// chained by [`Self::for_root`].
    fn with_path(mut self, path: std::path::PathBuf) -> Self {
        self.prettier.path = path;
        self
    }

    /// The single Tailwind predicate, same pattern as
    /// [`Self::is_embedded_formatting_enabled`]: every sorter-assembly site consults it
    /// (the sorter is napi-only; the pure build has no JS-side class order source).
    pub fn is_tailwind_enabled(&self) -> bool {
        self.config.is_tailwind_enabled()
    }

    /// [`Self::prettier_options`] for one `language`: its parser, plus the payload of the plugin it needs.
    pub fn prettier_options_for(&self, language: PrettierLanguage) -> serde_json::Value {
        let mut options = self.prettier_options().clone();
        crate::core::options::inject_parser(&mut options, language.parser());
        // e.g. svelte-in-mdx-in-md
        crate::core::options::inject_opt_in_plugin_payloads(&mut options, language, &self.config);
        options
    }

    /// The options JSON handed to Prettier
    /// (see [`crate::core::options::build_prettier_options`]).
    pub fn prettier_options(&self) -> &serde_json::Value {
        self.prettier.options.get_or_init(|| {
            crate::core::options::build_prettier_options(&self.config, &self.prettier.path)
        })
    }
}

/// Fallback invoked for [`Route::Prettier`] languages, with the routed language and the part's text:
/// the Doc path reads nothing else of the request.
///
/// Assembled only in napi builds ([`super::prettier_doc`]);
/// the pure Rust build passes `None` and these languages are deliberately preserved as-is.
pub type PrettierDocFallback = Arc<
    dyn for<'a> Fn(
            &FormatSession<'a>,
            PrettierLanguage,
            &str,
        ) -> Result<DispatchResponse<'a>, String>
        + Send
        + Sync,
>;

/// Build the `FormatDispatcher` carried by the root's `FormatSession`:
/// Rust formatters for the [`Route::Native`] branches (never re-routed to Prettier, even on failure),
/// `fallback` for the [`Route::Prettier`] set, deliberate preservation for the rest.
pub fn build_dispatcher(
    dispatch_config: Arc<ResolvedDispatchConfig>,
    fallback: Option<PrettierDocFallback>,
) -> FormatDispatcher {
    into_dispatcher(move |session, request| {
        let text = request.text;
        match route_embedded(request.language) {
            Route::Native(language) => {
                Ok(format_native(&language, || match language {
                    NativeLanguage::Js(source_type) => {
                        // A module for its reader, where the name's `Unambiguous` (`route_embedded`) reads a script with no `import` / `export`;
                        // a name that says otherwise (`cjs`, `cts`) keeps its reading
                        let source_type = source_type.with_module(
                            source_type.is_unambiguous()
                                && (request.parent_context_as::<JsAsModule>().is_some()
                                    || request.parent_context_as::<JsInSvelte>().is_some()
                                    || request.parent_context_as::<JsInMdx>().is_some()
                                    || request
                                        .parent_context_as::<JsInAstroExpression>()
                                        .is_some()),
                        );
                        let (root, embedded_in) = js_root_of(&request);
                        let in_mdx = request.parent_context_as::<JsInMdx>().is_some();
                        // A block's program may hold imports to sort
                        let mut options =
                            if matches!(root, JsRoot::Program { layout: ProgramLayout::Bare, .. })
                                && !in_mdx
                            {
                                dispatch_config.js_options()
                            } else {
                                dispatch_config.js_fragment_options()
                            };
                        if in_mdx {
                            // Neither imports nor Tailwind classes (`JsInMdx`)
                            options.sort_tailwindcss = None;
                        }
                        oxc_formatter::format_to_ir(
                            session,
                            text,
                            source_type,
                            options,
                            root,
                            embedded_in,
                            request.preformatted,
                        )
                    }
                    NativeLanguage::Graphql => oxc_formatter_graphql::format_to_ir(
                        session,
                        text,
                        dispatch_config.graphql_options(),
                    )
                    .map_err(Into::into),
                    NativeLanguage::Css(variant) => {
                        // css-in-js (typed `CssInJsTemplate` context) is always parsed as SCSS with `${}` placeholder markers.
                        // Any other caller gets the strict standalone grammar with the fence/request language's variant.
                        let (variant, embedded_in) = if request
                            .parent_context_as::<CssInJsTemplate>()
                            .is_some()
                        {
                            // A JS template literal's CSS (`css`/`styled` tags, a `<style jsx>` body)
                            (
                                CssVariant::Scss,
                                Some(CssEmbeddedIn::CssInJsTemplate(CssInJsTemplate::PLACEHOLDER)),
                            )
                        } else if request.parent_context_as::<CssInHtmlStyleAttribute>().is_some() {
                            // An HTML `style` attribute's declarations
                            (variant, Some(CssEmbeddedIn::HtmlStyleAttribute))
                        } else {
                            // A whole stylesheet: a `<style>` body, a Markdown code block
                            (variant, None)
                        };
                        oxc_formatter_css::format_to_ir(
                            session,
                            text,
                            dispatch_config.css_options(variant),
                            embedded_in,
                        )
                        .map_err(Into::into)
                    }
                    NativeLanguage::Yaml => oxc_formatter_yaml::format_to_ir(
                        session,
                        text,
                        dispatch_config.yaml_options(),
                    )
                    .map_err(Into::into),
                    NativeLanguage::Json(variant) => oxc_formatter_json::format_to_ir(
                        session,
                        text,
                        dispatch_config.json_options(variant),
                    )
                    .map_err(Into::into),
                    NativeLanguage::Markdown => {
                        // `~` fences in a JS template, and in Markdown nested in one (md-in-md-in-js)
                        let in_js_template =
                            request.parent_context_as::<MarkdownInJsTemplate>().is_some()
                                || request
                                    .parent_context_as::<XxxInMarkdownCodeBlock>()
                                    .is_some_and(|c| c.in_js_template);
                        oxc_formatter_markdown::format_to_ir(
                            session,
                            text,
                            dispatch_config.markdown_options(),
                            in_js_template,
                        )
                        .map_err(Into::into)
                    }
                    NativeLanguage::Toml => oxc_formatter_toml::format_to_ir(
                        session,
                        text,
                        dispatch_config.toml_options(),
                    )
                    .map_err(Into::into),
                    NativeLanguage::Html(variant) => {
                        // Every part is embedded in its parent, but a JSDoc code block, formatted on its own
                        let html_part = request.parent_context_as::<HtmlishEmbeddedIn>();
                        let embedded_in =
                            if let Some(c) = request.parent_context_as::<HtmlInJsTemplate>() {
                                // A JS template literal's HTML (`html` tag, Angular's `@Component` template), its `${}` placeholders
                                Some(HtmlishEmbeddedIn {
                                    indent_multiple_roots: c.indent_multiple_roots,
                                    placeholder: Some(HtmlInJsTemplate::PLACEHOLDER),
                                })
                            } else if let Some(&c) = html_part {
                                // A `<script type="text/html">` body in one: its parent's placeholders, its own layout
                                Some(HtmlishEmbeddedIn { indent_multiple_roots: false, ..c })
                            } else if request.parent_context_as::<XxxInJsdocFence>().is_some() {
                                // A JSDoc code block
                                None
                            } else {
                                // Any other part: a Markdown code block, a `<script type="text/html">` body
                                Some(HtmlishEmbeddedIn::default())
                            };
                        oxc_formatter_htmlish::format_to_ir(
                            session,
                            text,
                            dispatch_config.htmlish_options(variant),
                            embedded_in,
                        )
                        .map_err(Into::into)
                    }
                }))
            }

            // Prettier-served languages: Doc→IR fallback when available (napi),
            // deliberate skip otherwise (pure build).
            Route::Prettier(language) => {
                if let Some(fallback) = &fallback {
                    fallback(session, language, text)
                } else {
                    debug!(
                        "No fallback for Prettier language '{}' in this build, part stays as-is",
                        request.language
                    );
                    Ok(DispatchResponse::PreserveOriginal)
                }
            }

            // A language without a formatter is a deliberate skip, in every build
            Route::Unsupported => {
                debug!("No formatter for language '{}', part stays as-is", request.language);
                Ok(DispatchResponse::PreserveOriginal)
            }
        }
    })
}

/// Create a [`FormatDispatcher`] from a closure.
///
/// Passing the closure to this function gives it the signature which `FormatDispatcher` requires,
/// where the request's text has the same lifetime as the session's arena.
/// Rust does not infer that from type annotations on the closure's parameters.
fn into_dispatcher<F>(dispatch: F) -> FormatDispatcher
where
    F: for<'a, 'r> Fn(
            &FormatSession<'a>,
            DispatchRequest<'a, 'r>,
        ) -> Result<DispatchResponse<'a>, String>
        + Send
        + Sync
        + 'static,
{
    Arc::new(dispatch)
}

/// What the JS a request carries is ([`JsRoot`]) and what it is embedded in ([`JsEmbeddedIn`]), from the parent's marker.
fn js_root_of(request: &DispatchRequest<'_, '_>) -> (JsRoot, JsEmbeddedIn) {
    // An attribute's statements, on their own lines when they break
    let in_attribute = |semicolons| JsRoot::Program { semicolons, layout: ProgramLayout::Indented };
    let expression = |layout| ExpressionRoot {
        layout,
        tailwind_classes: false,
        ends_at_double_brace: false,
        reads_as_statements: false,
        sequence: HostSequence::Code,
        in_jsx_braces: false,
        regex_start_in_parens: false,
        host_suffix: 0,
    };
    if let Some(&part) = request.parent_context_as::<JsInVueTemplate>() {
        // Vue: a template's `{{ }}`, a directive's value, `v-for`'s and `v-slot`'s parts, `<script generic>`
        let root = match part {
            JsInVueTemplate::Interpolation => JsRoot::Expression(ExpressionRoot {
                ends_at_double_brace: true,
                ..expression(ExpressionLayout::Bare)
            }),
            JsInVueTemplate::Binding { tailwind_classes } => JsRoot::Expression(ExpressionRoot {
                tailwind_classes,
                ..expression(ExpressionLayout::Hug { literals: true })
            }),
            JsInVueTemplate::Expression { tailwind_classes, in_parens } => {
                JsRoot::Expression(ExpressionRoot {
                    tailwind_classes,
                    sequence: if in_parens {
                        HostSequence::InHostParens
                    } else {
                        HostSequence::Code
                    },
                    ..expression(ExpressionLayout::Hug { literals: false })
                })
            }
            JsInVueTemplate::HandlerExpression => JsRoot::Expression(ExpressionRoot {
                reads_as_statements: true,
                // `$event => (…)`
                sequence: HostSequence::InHostParens,
                ..expression(ExpressionLayout::Hug { literals: false })
            }),
            JsInVueTemplate::ForSource => JsRoot::Expression(expression(ExpressionLayout::Group)),
            JsInVueTemplate::Handler => in_attribute(ProgramSemicolons::MarksStatements),
            JsInVueTemplate::ForAlias => JsRoot::FunctionParams { parens: ParamsParens::WhenMany },
            JsInVueTemplate::SlotProps => JsRoot::FunctionParams { parens: ParamsParens::Never },
            JsInVueTemplate::ScriptGeneric => JsRoot::TypeParameters,
        };
        // Every one but an interpolation is a `"`-quoted attribute value
        let html_attribute_quote =
            (part != JsInVueTemplate::Interpolation).then_some(QuoteStyle::Double);
        return (
            root,
            JsEmbeddedIn { html_attribute_quote, inlines_code: true, ..JsEmbeddedIn::default() },
        );
    }
    if let Some(&part) = request.parent_context_as::<JsInAngularTemplate>() {
        // Angular: a template's `{{ }}`, a binding's value or piece of one, a block's parameters, `@let`
        let root = match part {
            JsInAngularTemplate::Interpolation | JsInAngularTemplate::ValueInterpolation => {
                ExpressionRoot { ends_at_double_brace: true, ..expression(ExpressionLayout::Bare) }
            }
            JsInAngularTemplate::Binding { tailwind_classes, .. } => ExpressionRoot {
                tailwind_classes,
                host_suffix: part.suffix_len(),
                ..expression(ExpressionLayout::Hug { literals: true })
            },
            JsInAngularTemplate::AttributePiece { tailwind_classes } => {
                ExpressionRoot { tailwind_classes, ..expression(ExpressionLayout::Bare) }
            }
            JsInAngularTemplate::BlockPiece => expression(ExpressionLayout::Bare),
        };
        let embedded_in = JsEmbeddedIn {
            // Every one but an interpolation's and a block's is a `"`-quoted attribute value
            html_attribute_quote: part.in_html_attribute().then_some(QuoteStyle::Double),
            // Angular compiles its own reading of the code: nothing is inlined
            inlines_code: false,
            // Its expression grammar, no trailing comma in calls and params included
            template_expressions_only: true,
            // Its pipes, which the template's printer writes as JS reads them
            pipes: true,
            ..JsEmbeddedIn::default()
        };
        return (JsRoot::Expression(root), embedded_in);
    }
    if let Some(&part) = request.parent_context_as::<JsInAstroExpression>() {
        // Astro: `{expr}` in text, an attribute's `a={expr}` and a spread's `{...expr}`, its markup at holes (the request's `preformatted`),
        // laid out as JSX's (one of no code as an empty container's); Astro puts the code in its output as written
        let JsInAstroExpression { position, tailwind_classes, hugs_tags } = part;
        let embedded_in = JsEmbeddedIn {
            inlines_code: true,
            jsx_markup: Some(JsxMarkup {
                children: JsInAstroExpression::MARKUP_CHILDREN,
                reads_raw_text: JsInAstroExpression::READS_RAW_TEXT,
                js_string_attributes: JsInAstroExpression::JS_STRING_ATTRIBUTES,
            }),
            tailwind_bound_attribute: Some(JsInAstroExpression::TAILWIND_BOUND_ATTRIBUTE),
            ..JsEmbeddedIn::default()
        };
        let layout = match position {
            // The host breaks one hugging the tags at its braces, as Vue's `{{ }}`
            _ if hugs_tags => ExpressionLayout::Bare,
            AstroExpressionPosition::Child => ExpressionLayout::JsxContainer { child: true },
            AstroExpressionPosition::Attribute | AstroExpressionPosition::Prop => {
                ExpressionLayout::JsxContainer { child: false }
            }
            AstroExpressionPosition::Spread => ExpressionLayout::JsxSpread,
            AstroExpressionPosition::Markup => ExpressionLayout::Bare,
            AstroExpressionPosition::Empty => return (JsRoot::EmptyJsxContainer, embedded_in),
        };
        // A sequence prints in parens where the host reads the code as one value
        let sequence = if position.reads_as_one_value() {
            HostSequence::InHostParens
        } else {
            HostSequence::Code
        };
        return (
            JsRoot::Expression(ExpressionRoot {
                sequence,
                in_jsx_braces: position != AstroExpressionPosition::Markup,
                tailwind_classes,
                ..expression(layout)
            }),
            embedded_in,
        );
    }
    if let Some(&part) = request.parent_context_as::<JsInSvelte>() {
        // Svelte: a tag's expression as a JSX child container's, an attribute's as a JSX attribute container's, a hug's and a block's head bare,
        // a declaration tag's statement without its `;`, a pattern, a snippet's parameters;
        // its compiler reads a sequence in braces as one value, and its own AST of the code, inlining none of it
        // Each in braces: an assignment prints in parens (`{(a = b)}`), as JSX's does
        let expression = |layout| ExpressionRoot { in_jsx_braces: true, ..expression(layout) };
        let root = match part {
            JsInSvelte::Child { after_brace } => JsRoot::Expression(ExpressionRoot {
                regex_start_in_parens: after_brace,
                ..expression(ExpressionLayout::JsxContainer { child: true })
            }),
            // The host breaks a hug and a block's head at their delimiters (`write_tag`, `write_head`)
            JsInSvelte::HuggedChild { after_brace } => JsRoot::Expression(ExpressionRoot {
                regex_start_in_parens: after_brace,
                ..expression(ExpressionLayout::Bare)
            }),
            // In a quoted value, nothing breaks around it: the value's text is around it
            JsInSvelte::Head | JsInSvelte::ValueInterpolation => {
                JsRoot::Expression(expression(ExpressionLayout::Bare))
            }
            JsInSvelte::Attribute { tailwind_classes } => JsRoot::Expression(ExpressionRoot {
                tailwind_classes,
                ..expression(ExpressionLayout::JsxContainer { child: false })
            }),
            // `bind:value={get, set}`: Svelte reads a sequence as a getter and a setter
            JsInSvelte::Binding => JsRoot::Expression(ExpressionRoot {
                sequence: HostSequence::Values,
                ..expression(ExpressionLayout::JsxContainer { child: false })
            }),
            // `{@debug a, b}`: Svelte reads its identifiers
            JsInSvelte::Debug => JsRoot::Expression(ExpressionRoot {
                sequence: HostSequence::Values,
                ..expression(ExpressionLayout::Group)
            }),
            JsInSvelte::Declaration => JsRoot::Program {
                semicolons: ProgramSemicolons::LoneDeclarationOmitted,
                layout: ProgramLayout::Bare,
            },
            JsInSvelte::Pattern => JsRoot::FunctionParams { parens: ParamsParens::Never },
            // `{#snippet f(…)}`'s, with their parens
            JsInSvelte::Parameters => JsRoot::FunctionParams { parens: ParamsParens::Function },
            JsInSvelte::TypeParameters | JsInSvelte::ScriptGenerics => JsRoot::TypeParameters,
        };
        // In a `"`-quoted value, its strings take `'`
        let html_attribute_quote =
            matches!(part, JsInSvelte::ValueInterpolation | JsInSvelte::ScriptGenerics)
                .then_some(QuoteStyle::Double);
        return (
            root,
            JsEmbeddedIn { html_attribute_quote, inlines_code: false, ..JsEmbeddedIn::default() },
        );
    }
    if let Some(&part) = request.parent_context_as::<JsInMdx>() {
        // MDX: `{expr}`, an attribute's `a={expr}` and a spread's `{...expr}`, laid out as JSX's, and its `import` / `export` blocks;
        // its compiler reads the code, so a sequence is one value there, but for a spread's: `{...a, b}` is an error, which parens would hide
        let layout = match part {
            JsInMdx::Child => ExpressionLayout::JsxContainer { child: true },
            JsInMdx::Attribute => ExpressionLayout::JsxContainer { child: false },
            JsInMdx::Spread => ExpressionLayout::JsxSpread,
            JsInMdx::Empty => return (JsRoot::EmptyJsxContainer, JsEmbeddedIn::default()),
            JsInMdx::Esm => {
                let root = JsRoot::Program {
                    semicolons: ProgramSemicolons::AsOptions,
                    layout: ProgramLayout::Bare,
                };
                return (root, JsEmbeddedIn::default());
            }
        };
        return (
            JsRoot::Expression(ExpressionRoot { in_jsx_braces: true, ..expression(layout) }),
            JsEmbeddedIn { inlines_code: part == JsInMdx::Spread, ..JsEmbeddedIn::default() },
        );
    }
    if let Some(handler) = request.parent_context_as::<JsInHtmlEventHandler>() {
        // An HTML `on*` attribute's statements
        let root = in_attribute(ProgramSemicolons::LoneExpressionOmitted);
        return (
            root,
            JsEmbeddedIn {
                html_attribute_quote: Some(if handler.single_quoted {
                    QuoteStyle::Single
                } else {
                    QuoteStyle::Double
                }),
                ..JsEmbeddedIn::default()
            },
        );
    }
    // A program: a `<script>` body, a Markdown code block (which shows a lone JSX snippet), a JSDoc code block
    let semicolons = if request.parent_context_as::<XxxInMarkdownCodeBlock>().is_some() {
        ProgramSemicolons::LoneJsxOmitted
    } else {
        ProgramSemicolons::AsOptions
    };
    let root = JsRoot::Program { semicolons, layout: ProgramLayout::Bare };
    (root, JsEmbeddedIn::default())
}

/// Runs one native branch: JS's syntax error is a `SyntaxError`, any other failure a deliberate skip (the part stays as written),
/// never an operational error.
fn format_native<'a>(
    language: &NativeLanguage,
    format_to_ir: impl FnOnce() -> Result<EmbeddedIr<'a>, EmbeddedError>,
) -> DispatchResponse<'a> {
    let language = language.trace_label();
    debug_span!("oxfmt::embed::format_to_ir", language).in_scope(|| match format_to_ir() {
        Ok(embedded) => DispatchResponse::Formatted(embedded),
        Err(EmbeddedError::Syntax(err)) => DispatchResponse::SyntaxError(err),
        Err(EmbeddedError::Unformattable(err)) => {
            debug!("native '{language}' format_to_ir failed, part stays as-is: {err}");
            DispatchResponse::PreserveOriginal
        }
    })
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    #[cfg(feature = "napi")]
    use cow_utils::CowUtils;

    use oxc_allocator::Allocator;
    use oxc_formatter_core::{
        CoreFormatOptions, DispatchRequest, DispatchResponse, FormatElement, FormatSession,
        InputKind, Preformatted, PrinterOptions, SessionServices, SourceRun,
    };
    use oxc_formatter_htmlish::{AstroExpressionPosition, JsInAstroExpression, JsInVueTemplate};
    use oxc_formatter_markdown::{MarkdownFormatOptions, MarkdownVariant, format_with_session};

    use super::{ResolvedDispatchConfig, build_dispatcher};
    use crate::core::{options::ValidatedOptions, oxfmtrc::FormatConfig};

    fn dispatch_config() -> Arc<ResolvedDispatchConfig> {
        dispatch_config_of(FormatConfig::default())
    }

    fn dispatch_config_of(config: FormatConfig) -> Arc<ResolvedDispatchConfig> {
        Arc::new(ResolvedDispatchConfig::new(
            Arc::new(config),
            Arc::new(ValidatedOptions { core: CoreFormatOptions::default(), sort_imports: None }),
        ))
    }

    /// Every language the routing table claims as native must format
    /// WITHOUT a fallback installed
    /// (an accidentally dropped [`route_embedded`](crate::core::language::route_embedded) entry would fall through to `PreserveOriginal` and fail here).
    #[test]
    fn every_native_language_dispatches() {
        let allocator = Allocator::default();
        let session = FormatSession::with_services(
            &allocator,
            InputKind::PhysicalFile,
            SessionServices {
                dispatcher: Some(build_dispatcher(dispatch_config(), None)),
                ..SessionServices::default()
            },
        );

        for language in [
            "js",
            "javascript",
            "jsx",
            "mjs",
            "cjs",
            "ts",
            "typescript",
            "angular-ts",
            "mts",
            "cts",
            "tsx",
            "graphql",
            "gql",
            "css",
            "postcss",
            "scss",
            "less",
            "yaml",
            "yml",
            "json",
            "jsonc",
            "json5",
            "markdown",
            "md",
            "toml",
            "html",
            "vue",
            "angular-html",
            "angular",
            "astro",
            "svelte",
        ] {
            let text = match language {
                "graphql" | "gql" => "{ a }",
                "css" | "postcss" | "scss" | "less" => "a { color: red }",
                "yaml" | "yml" => "a: 1",
                "json" | "jsonc" | "json5" => "{ \"a\": 1 }",
                "markdown" | "md" => "#  a",
                "html" => "<p>  a  </p>",
                "vue" => "<template><p>{{ a }}</p></template>",
                "angular-html" | "angular" => "<p>{{ a }}</p>",
                "astro" => "---\nconst  a=1\n---\n<p>{a}</p>",
                "svelte" => "<script>let  a=1</script>\n<p>{a}</p>",
                _ => "a  =  1",
            };
            let response = session.dispatch(DispatchRequest {
                language,
                text,
                input_kind: InputKind::Fragment,
                parent_context: None,
                preformatted: None,
                host_language: false,
            });
            assert!(
                matches!(response, Ok(DispatchResponse::Formatted(_))),
                "language '{language}' did not dispatch natively"
            );
        }
    }

    /// JS's syntax error is a `SyntaxError`, its labels in the part's text (`(a +⏎)` fails at the wrapper's `)`);
    /// code that parses but does not format is `PreserveOriginal`.
    #[test]
    fn js_syntax_error_is_told_from_unformattable_code() {
        let allocator = Allocator::default();
        let session = FormatSession::with_services(
            &allocator,
            InputKind::PhysicalFile,
            SessionServices {
                dispatcher: Some(build_dispatcher(dispatch_config(), None)),
                ..SessionServices::default()
            },
        );
        let dispatch = |text| {
            session.dispatch(DispatchRequest {
                language: "js",
                text,
                input_kind: InputKind::Fragment,
                // Inlined: a top-level sequence does not format
                parent_context: Some(&JsInVueTemplate::Interpolation),
                preformatted: None,
                host_language: false,
            })
        };
        assert!(matches!(dispatch("a, b"), Ok(DispatchResponse::PreserveOriginal)));
        let Ok(DispatchResponse::SyntaxError(err)) = dispatch("a +") else {
            panic!("`a +` is a syntax error");
        };
        let labels = &err.labels;
        assert!(!labels.is_empty() && labels.iter().all(|l| l.span().end <= 3), "{labels:?}");
    }

    /// JS writes the markup its host formatted first at the element of its offset (Astro's `{a && <b>x</b>}`),
    /// prints the code as written from the host's source where both ends map into it, and fails where one does not,
    /// or a part's markup would be lost.
    #[test]
    fn js_writes_preformatted_markup_at_its_holes() {
        // `ignored`'s code a run of the source, the hole between two points
        static RUNS: [SourceRun; 3] = [
            SourceRun { at: 0, src: 1, len: 26 },
            SourceRun { at: 26, src: 27, len: 0 },
            SourceRun { at: 30, src: 36, len: 0 },
        ];
        let allocator = Allocator::default();
        let session = FormatSession::with_services(
            &allocator,
            InputKind::PhysicalFile,
            SessionServices {
                dispatcher: Some(build_dispatcher(dispatch_config(), None)),
                ..SessionServices::default()
            },
        );
        let markup: &[FormatElement<'_>] = &[FormatElement::token("<b>x</b>")];
        let format = |text: &'static str, at: u32, runs: &'static [SourceRun]| {
            let parts = &*allocator.alloc_slice_copy(&[(at, markup)]);
            let source = "{// prettier-ignore\na  &&  <b   y />}";
            let request = DispatchRequest {
                language: "tsx",
                text,
                input_kind: InputKind::Fragment,
                parent_context: None,
                preformatted: Some(Preformatted { source, runs, masked: &[], parts }),
                host_language: false,
            };
            session.dispatch_to_string(request, PrinterOptions::default()).unwrap()
        };
        assert_eq!(format("a&&<x/>", 3, &[]).as_deref(), Some("a && <b>x</b>;"));
        let ignored = "// prettier-ignore\na  &&  <x/>";
        assert_eq!(
            format(ignored, 26, &RUNS).as_deref(),
            Some("// prettier-ignore\na  &&  <b   y />;")
        );
        // An end mapping nowhere
        assert_eq!(format(ignored, 26, &RUNS[..2]), None);
        assert_eq!(format("a&&<x/>", 4, &[]), None);
    }

    /// An Astro expression's JS gets its markup from the dispatcher.
    #[test]
    fn astro_expression_hands_js_its_markup_holes() {
        let allocator = Allocator::default();
        let session = FormatSession::with_services(
            &allocator,
            InputKind::PhysicalFile,
            SessionServices {
                dispatcher: Some(build_dispatcher(dispatch_config(), None)),
                ..SessionServices::default()
            },
        );
        let markup: &[FormatElement<'_>] = &[FormatElement::token("<b>x</b>")];
        let parts = [(3, markup)];
        let request = DispatchRequest {
            language: "tsx",
            text: "a&&<x/>",
            input_kind: InputKind::Fragment,
            parent_context: Some(&JsInAstroExpression {
                position: AstroExpressionPosition::Child,
                tailwind_classes: false,
                hugs_tags: false,
            }),
            preformatted: Some(Preformatted { source: "", runs: &[], masked: &[], parts: &parts }),
            host_language: true,
        };
        let printed = session.dispatch_to_string(request, PrinterOptions::default()).unwrap();
        assert_eq!(printed.as_deref(), Some("a && <b>x</b>"));
    }

    /// A sequence reads as one value in a child and a prop, so it prints in parens there (`${(a, b)}`),
    /// but as more than one in an attribute's and a spread's call arguments, so it stays as written there.
    #[test]
    fn astro_sequence_formats_where_it_reads_as_one_value() {
        let allocator = Allocator::default();
        let session = FormatSession::with_services(
            &allocator,
            InputKind::PhysicalFile,
            SessionServices {
                dispatcher: Some(build_dispatcher(dispatch_config(), None)),
                ..SessionServices::default()
            },
        );
        let format = |position| {
            let part = JsInAstroExpression { position, tailwind_classes: false, hugs_tags: false };
            let request = DispatchRequest {
                language: "tsx",
                text: "a,b",
                input_kind: InputKind::Fragment,
                parent_context: Some(&part),
                preformatted: None,
                host_language: true,
            };
            // Its layout is the host's group's, which this prints without
            let printed = session.dispatch_to_string(request, PrinterOptions::default()).unwrap();
            printed.map(|printed| printed.trim().to_string())
        };
        assert_eq!(format(AstroExpressionPosition::Child).as_deref(), Some("(a, b)"));
        assert_eq!(format(AstroExpressionPosition::Prop).as_deref(), Some("(a, b)"));
        assert_eq!(format(AstroExpressionPosition::Attribute), None);
        assert_eq!(format(AstroExpressionPosition::Spread), None);
    }

    /// Pure-build criterion: the native registry dispatches YAML with no fallback installed.
    #[test]
    fn native_yaml_dispatch_works_without_fallback() {
        let allocator = Allocator::default();
        let session = FormatSession::with_services(
            &allocator,
            InputKind::PhysicalFile,
            SessionServices {
                dispatcher: Some(build_dispatcher(dispatch_config(), None)),
                ..SessionServices::default()
            },
        );

        let response = session.dispatch(DispatchRequest {
            language: "yaml",
            text: "a:   1",
            input_kind: InputKind::Fragment,
            parent_context: None,
            preformatted: None,
            host_language: false,
        });
        assert!(matches!(response, Ok(DispatchResponse::Formatted(_))));
    }

    /// Both non-native routes preserve without a fallback installed:
    /// a Prettier-served language (pure-build behavior) and a fully unsupported one.
    #[test]
    fn non_native_language_without_fallback_preserves_original() {
        let allocator = Allocator::default();
        let session = FormatSession::with_services(
            &allocator,
            InputKind::PhysicalFile,
            SessionServices {
                dispatcher: Some(build_dispatcher(dispatch_config(), None)),
                ..SessionServices::default()
            },
        );

        for (language, text) in [("mdx", "# a"), ("ini", "a = 1")] {
            let response = session.dispatch(DispatchRequest {
                language,
                text,
                input_kind: InputKind::Fragment,
                parent_context: None,
                preformatted: None,
                host_language: false,
            });
            assert!(
                matches!(response, Ok(DispatchResponse::PreserveOriginal)),
                "language '{language}' should be preserved without a fallback"
            );
        }
    }

    /// `source` as MDX, under `embeddedLanguageFormatting: off`; an error as its first label's text.
    fn format_mdx(source: &str) -> Result<String, String> {
        let allocator = Allocator::default();
        let session = FormatSession::with_services(
            &allocator,
            InputKind::PhysicalFile,
            SessionServices {
                dispatcher: Some(build_dispatcher(dispatch_config(), None)),
                embedded_languages_off: true,
                ..SessionServices::default()
            },
        );
        let options = MarkdownFormatOptions { variant: MarkdownVariant::Mdx, ..Default::default() };
        match format_with_session(&session, source, options) {
            Ok(formatted) => Ok(formatted.print().unwrap().into_code()),
            Err(err) => Err(source[err.labels[0].offset() as usize..].to_string()),
        }
    }

    /// MDX's JS is its own language: formatted under `off`, where a code fence is not.
    /// It goes over lines but in text, and a template literal keeps its value: MDX takes the container's columns and 2 more off its lines.
    #[test]
    fn mdx_formats_its_js() {
        let source = "\
import {A} from './a'
export const b={c:'d'}

# {props.a+1} {/*  c  */}

<A b={[
{c: 'd'}]} {...e}>
<A b={`
  c
    d`} e={()=>{f()}} />
{ /* comment */ }
{a.map(b=>{return <B {...b}/>})}
</A>

text <A b={()=>{c()}} d={{e:1}}>f</A> {a
 +b}

- <A b={{c:1}} c={d,e} {...f, g} />
- <A b={[
  {c:1}]} />
- > <A b={`
  >   c
  >
  >     d`} e={1} />

```js
a  =  1
```
";
        let expected = "\
import { A } from \"./a\";
export const b = { c: \"d\" };

# {props.a + 1} {/*  c  */}

<A b={[{ c: \"d\" }]} {...e}>
  <A
    b={`
  c
    d`}
    e={() => {
      f();
    }}
  />
  {/* comment */}
  {a.map((b) => {
    return <B {...b} />;
  })}
</A>

text <A b={()=>{c()}} d={{ e: 1 }}>f</A> {a
 +b}

- <A b={{ c: 1 }} c={(d, e)} {...f, g} />
- <A b={[{ c: 1 }]} />
- > <A
  >   b={`
  >   c
  >
  >     d`}
  >   e={1}
  > />

```js
a  =  1
```
";
        assert_eq!(format_mdx(source).as_deref(), Ok(expected));
        assert_eq!(format_mdx(expected).as_deref(), Ok(expected));
    }

    #[test]
    #[cfg(feature = "napi")]
    fn mdx_sorts_no_tailwind_classes() {
        let config = serde_json::from_str(r#"{ "sortTailwindcss": true }"#).unwrap();
        let allocator = Allocator::default();
        let session = FormatSession::with_services(
            &allocator,
            InputKind::PhysicalFile,
            SessionServices {
                dispatcher: Some(build_dispatcher(dispatch_config_of(config), None)),
                tailwind_sorter: Some(Arc::new(|classes| {
                    classes.iter().map(|_| "sorted".to_string()).collect()
                })),
                ..SessionServices::default()
            },
        );
        let options = MarkdownFormatOptions { variant: MarkdownVariant::Mdx, ..Default::default() };
        let source = "\
export const a = <A className=\"b a\" />;
export const b = css`
  a {
    @apply b embedded;
  }
`;

<A className=\"b a\" c={<A className=\"b a\" />} />

{<A className=\"b a\" />}

text {<A className=\"b a\" />}

```jsx
<A className=\"b embedded\" />
```
";
        let formatted = format_with_session(&session, source, options).unwrap();
        assert_eq!(
            formatted.print().unwrap().into_code(),
            source.cow_replace("b embedded", "sorted")
        );
    }

    /// Where MDX's `{}` end depends on JS: a syntax error is the file's, in what prints as written too.
    #[test]
    fn mdx_js_syntax_error_is_the_files() {
        for (source, at) in [
            ("a {b c}", "c}"),
            ("\u{feff}a\r\n\r\n{b c}", "c}"),
            ("> - {a\n>   b}", "b}"),
            ("<A b={} />", "} />"),
            ("<A {b} />", "{b} />"),
            ("<A {...} />", "} />"),
            ("<A {...a b} />", "b} />"),
            ("import a from", ""),
        ] {
            assert_eq!(format_mdx(source).as_ref().map_err(String::as_str), Err(at), "{source}");
        }
        // A comment is no error where no value has to be
        assert!(format_mdx("{} {/* a */}").is_ok());
        assert!(format_mdx("<A {...a,} />").is_ok());
        assert!(format_mdx("<A {...a, /* b */} />").is_ok());
    }
}
