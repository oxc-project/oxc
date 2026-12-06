use lazy_regex::{Regex, RegexBuilder};
use rustc_hash::FxHashSet;
use schemars::JsonSchema;
use serde::Deserialize;

use oxc_ast::{
    AstKind,
    ast::{
        BindingPattern, BindingProperty, BindingRestElement, Expression, FormalParameters,
        ObjectPropertyKind, PropertyKey, TSSignature, TSThisParameter, TSType, TSTypeAnnotation,
    },
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::JSDoc;
use oxc_span::{GetSpan, Span};

use crate::{
    AstNode,
    context::LintContext,
    fixer::{RuleFix, RuleFixer},
    rule::{DefaultRuleConfig, Rule},
    utils::{get_function_nearest_jsdoc_node, should_ignore_as_internal, should_ignore_as_private},
};

#[derive(Debug, Default, Clone)]
pub struct CheckParamNames(Box<CheckParamNamesInner>);

#[derive(Debug, Clone)]
struct CheckParamNamesInner {
    config: CheckParamNamesConfig,
    check_types_regex: Regex,
}

impl Default for CheckParamNamesInner {
    fn default() -> Self {
        let config = CheckParamNamesConfig::default();
        let check_types_regex = regex_from_string(&config.check_types_pattern)
            .expect("default `checkTypesPattern` is a valid regex pattern");
        Self { config, check_types_regex }
    }
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
struct CheckParamNamesConfig {
    /// Allow extra `@param` definitions (e.g. representing future expected or virtual params)
    /// without needing their presence within the function signature.
    /// Other inconsistencies between `@param`s and the function parameters are still reported.
    allow_extra_trailing_param_docs: bool,
    /// Whether to auto-fix a mismatched `@param` name to the corresponding function parameter name.
    /// A suggestion is always offered.
    bad_param_names: bool,
    /// Whether to report `@param` definitions whose names match the function parameters
    /// but appear in a different order.
    bad_param_order: bool,
    /// Whether to check destructured properties.
    check_destructured: bool,
    /// Require that rest properties are documented and that any extraneous properties
    /// (which may have been within the rest property) are documented.
    check_rest_property: bool,
    /// Regular expression for the types whose destructured content should be checked.
    /// The `/` delimiters are optional, but necessary to add flags (e.g. `/^object$/i`).
    check_types_pattern: String,
    /// Whether to allow documenting extra properties which are not actually destructured.
    /// Extra properties are always reported if another item at the same level is destructured.
    disable_extra_property_reporting: bool,
    /// Whether to avoid checks for missing `@param` definitions, allowing them to be omitted.
    disable_missing_param_checks: bool,
    /// Whether to report duplicate `@param` definitions.
    duplicate_params: bool,
    /// Reorder non-nested `@param` definitions to match the function signature and
    /// auto-remove duplicates (based on identical names).
    enable_fixer: bool,
    /// Whether to auto-remove a `@param` that has no corresponding function parameter.
    /// A suggestion is always offered.
    extra_params: bool,
    /// Treat the keys of a plain object supplied as a default value of a destructured
    /// property as properties which can be documented.
    use_default_object_properties: bool,
}

impl Default for CheckParamNamesConfig {
    fn default() -> Self {
        Self {
            allow_extra_trailing_param_docs: false,
            bad_param_names: false,
            bad_param_order: true,
            check_destructured: true,
            check_rest_property: false,
            check_types_pattern: "/^(?:[oO]bject|[aA]rray|PlainObject|Generic(?:Object|Array))$/"
                .to_string(),
            disable_extra_property_reporting: false,
            disable_missing_param_checks: false,
            duplicate_params: true,
            enable_fixer: false,
            extra_params: false,
            use_default_object_properties: false,
        }
    }
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Ensures that parameter names in JSDoc match those in the function declaration,
    /// that `@param` names are not duplicated, and that nested `@param` paths have roots.
    ///
    /// ### Why is this bad?
    ///
    /// Mismatched, misordered or duplicated `@param` names make the documentation
    /// wrong or confusing for anyone reading or generating docs from it.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// /**
    ///  * @param Foo
    ///  */
    /// function quux (foo) {}
    ///
    /// /**
    ///  * @param foo
    ///  * @param foo
    ///  */
    /// function quux (foo) {}
    ///
    /// /**
    ///  * @param bar
    ///  * @param foo
    ///  */
    /// function quux (foo, bar) {}
    ///
    /// /**
    ///  * @param foo.bar
    ///  */
    /// function quux (foo) {}
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// /**
    ///  * @param foo
    ///  * @param bar
    ///  */
    /// function quux (foo, bar) {}
    ///
    /// /**
    ///  * @param {object} foo
    ///  * @param {string} foo.bar
    ///  */
    /// function quux (foo) {}
    ///
    /// /**
    ///  * @param root
    ///  * @param root.foo
    ///  */
    /// function quux ({ foo }) {}
    /// ```
    CheckParamNames,
    jsdoc,
    correctness,
    recommended,
    conditional_fix_suggestion,
    config = CheckParamNamesConfig,
    version = "next",
    short_description =
        "Ensures that parameter names in JSDoc match those in the function declaration.",
);

impl Rule for CheckParamNames {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::Error> {
        let config = DefaultRuleConfig::<CheckParamNamesConfig>::from_value(value)?.into_inner();
        let check_types_regex =
            regex_from_string(&config.check_types_pattern).map_err(serde::de::Error::custom)?;
        Ok(Self(Box::new(CheckParamNamesInner { config, check_types_regex })))
    }

    fn run_once(&self, ctx: &LintContext) {
        // `eslint-plugin-jsdoc` reports invalid settings once per file and skips the rule
        if let Some(message) = ctx.settings().jsdoc.structured_tags_error() {
            ctx.diagnostic(
                OxcDiagnostic::warn(message)
                    .with_help("Fix `settings.jsdoc.structuredTags`.")
                    .with_label(Span::empty(0)),
            );
        }
    }

    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let (this_param, params, is_signature) = match node.kind() {
            AstKind::Function(func) => (func.this_param.as_deref(), &*func.params, false),
            AstKind::ArrowFunctionExpression(arrow) => (None, &*arrow.params, false),
            AstKind::TSMethodSignature(method) => {
                (method.this_param.as_deref(), &*method.params, true)
            }
            AstKind::TSPropertySignature(prop) => {
                let Some(TSType::TSFunctionType(func_type)) =
                    prop.type_annotation.as_ref().map(|annotation| &annotation.type_annotation)
                else {
                    return;
                };
                (func_type.this_param.as_deref(), &*func_type.params, true)
            }
            _ => return,
        };

        let signature_jsdoc;
        let jsdoc = if is_signature {
            // Semantic does not attach JSDoc to interface or type literal members
            let Some(jsdoc) = leading_jsdoc(node.kind().span(), ctx) else { return };
            signature_jsdoc = jsdoc;
            &signature_jsdoc
        } else {
            let Some(jsdoc_node) = get_function_nearest_jsdoc_node(node, ctx) else { return };
            let Some(jsdoc) = ctx.jsdoc().get_one_by_node(ctx.nodes(), jsdoc_node) else {
                return;
            };
            jsdoc
        };

        let settings = &ctx.settings().jsdoc;
        if settings.structured_tags_error().is_some() {
            return;
        }
        if should_ignore_as_private(jsdoc, settings) || should_ignore_as_internal(jsdoc, settings) {
            return;
        }

        if let Some(message) = settings.check_blocked_tag_name("param") {
            // `eslint-plugin-jsdoc` reports a `false` preference without a trailing period, unlike
            // the shared `check-tag-names` wording; a custom message (borrowed) is used as is.
            let message = match message {
                std::borrow::Cow::Owned(_) => "Unexpected tag `@param`".to_string(),
                std::borrow::Cow::Borrowed(message) => message.to_string(),
            };
            if let Some(tag) = jsdoc.tags().iter().find(|tag| tag.kind.parsed() == "param") {
                ctx.diagnostic(
                    OxcDiagnostic::warn(message)
                        .with_help(
                            "Remove the tag, or allow it in `settings.jsdoc.tagNamePreference`.",
                        )
                        .with_label(tag.kind.span),
                );
            }
            return;
        }

        let target_tag_name = settings.resolve_tag_name("param");
        let checker = Checker::new(jsdoc, target_tag_name, ctx);
        if checker.param_tags.is_empty() {
            return;
        }

        let function_parameter_names = get_function_parameter_names(
            this_param,
            params,
            self.0.config.use_default_object_properties,
            ctx.source_text(),
        );

        let is_error = checker.validate_parameter_names(&self.0, &function_parameter_names);
        if is_error || !self.0.config.check_destructured {
            return;
        }

        checker.validate_parameter_names_deep();
    }
}

/// The nearest JSDoc comment directly before `span`, like the one Semantic attaches to declarations.
fn leading_jsdoc<'a>(span: Span, ctx: &LintContext<'a>) -> Option<JSDoc<'a>> {
    let comments = ctx.semantic().comments();
    let end = comments.partition_point(|comment| comment.span.start < span.start);
    let comment = comments[..end]
        .iter()
        .rev()
        .take_while(|comment| comment.attached_to == span.start)
        .find(|comment| comment.is_jsdoc())?;
    let content = comment.content_span();
    // Skip the leading `*` of `/**`
    let jsdoc_span = Span::new(content.start + 1, content.end);
    Some(JSDoc::new(jsdoc_span.source_text(ctx.source_text()), jsdoc_span))
}

/// Port of `getRegexFromString`: accepts `pattern` or `/pattern/flags`.
fn regex_from_string(regex_string: &str) -> Result<Regex, lazy_regex::regex::Error> {
    let (pattern, flags) = regex_string
        .strip_prefix('/')
        .and_then(|rest| {
            let end = rest.rfind('/')?;
            let flags = &rest[end + 1..];
            flags.chars().all(|c| "gimyvus".contains(c)).then(|| (&rest[..end], flags))
        })
        .unwrap_or((regex_string, ""));

    RegexBuilder::new(pattern)
        .case_insensitive(flags.contains('i'))
        .multi_line(flags.contains('m'))
        .dot_matches_new_line(flags.contains('s'))
        .build()
}

/// Mirrors the name shape of a rest element in `eslint-plugin-jsdoc`'s `getFunctionParameterNames`.
#[derive(Debug, Clone)]
enum RestName {
    Name(String),
    /// `...[a, b]`
    Elements(Vec<Option<String>>),
    Undefined,
}

impl RestName {
    /// JS `String(name)`
    fn to_js_string(&self) -> String {
        match self {
            Self::Name(name) => name.clone(),
            Self::Elements(names) => names
                .iter()
                .map(|name| name.as_deref().unwrap_or_default())
                .collect::<Vec<_>>()
                .join(","),
            Self::Undefined => "undefined".to_string(),
        }
    }
}

/// Mirrors `ParamNameInfo` of `eslint-plugin-jsdoc`'s `getFunctionParameterNames`.
#[derive(Debug, Clone)]
enum ParamInfo {
    /// A plain string name
    Name(String),
    /// `{ name, restElement, isRestProperty }`
    Object {
        name: RestName,
        rest_element: bool,
        is_rest_property: bool,
    },
    /// `[name, ParamInfo[]]`
    List(Option<String>, Vec<ParamInfo>),
    /// `[name, FlattenedRootInfo]`
    Flattened(Option<String>, Flattened),
    Undefined,
}

#[derive(Debug, Clone, Default)]
struct Flattened {
    has_property_rest: bool,
    has_rest_element: bool,
    names: Vec<String>,
    rests: Vec<bool>,
    annotation_param_name: Option<String>,
}

/// Port of `flattenRoots`.
fn flatten_roots(params: &[ParamInfo], root: &str) -> Flattened {
    let mut result = Flattened::default();

    for cur in params {
        match cur {
            ParamInfo::List(name, _) | ParamInfo::Flattened(name, _) => {
                let nested = match cur {
                    ParamInfo::List(_, items) => items.clone(),
                    ParamInfo::Flattened(_, flattened) => {
                        if flattened.has_rest_element {
                            result.has_rest_element = true;
                        }
                        if flattened.has_property_rest {
                            result.has_property_rest = true;
                        }
                        flattened.names.iter().cloned().map(ParamInfo::Name).collect()
                    }
                    _ => unreachable!(),
                };

                let new_root = if root.is_empty() {
                    name.clone().unwrap_or_default()
                } else {
                    format!("{root}.{}", name.as_deref().unwrap_or("undefined"))
                };
                let flattened = flatten_roots(&nested, &new_root);
                if flattened.has_rest_element {
                    result.has_rest_element = true;
                }
                if flattened.has_property_rest {
                    result.has_property_rest = true;
                }

                result.names.extend(
                    std::iter::once(new_root)
                        .chain(flattened.names)
                        .filter(|name| !name.is_empty()),
                );
                result.rests.push(false);
                result.rests.extend(flattened.rests);
            }
            ParamInfo::Object { name, rest_element, is_rest_property } => {
                if *is_rest_property {
                    result.has_property_rest = true;
                    result.rests.push(true);
                } else {
                    result.rests.push(false);
                }
                if *rest_element {
                    result.has_rest_element = true;
                }
                let name = name.to_js_string();
                result.names.push(if root.is_empty() { name } else { format!("{root}.{name}") });
            }
            ParamInfo::Name(name) => {
                result.rests.push(false);
                result.names.push(if root.is_empty() {
                    name.clone()
                } else {
                    format!("{root}.{name}")
                });
            }
            ParamInfo::Undefined => {}
        }
    }

    result
}

/// `key.name` of an ESTree property key
fn key_name(key: &PropertyKey) -> Option<String> {
    match key {
        PropertyKey::StaticIdentifier(ident) => Some(ident.name.to_string()),
        PropertyKey::Identifier(ident) => Some(ident.name.to_string()),
        _ => None,
    }
}

/// The `Property` key fallback of `getParamName`: identifier name, or literal `raw`.
fn key_name_or_raw(key: &PropertyKey, source_text: &str) -> ParamInfo {
    if let Some(name) = key_name(key) {
        return ParamInfo::Name(name);
    }
    match key {
        PropertyKey::StaticStringLiteral(_)
        | PropertyKey::StaticNumericLiteral(_)
        | PropertyKey::StaticBigIntLiteral(_)
        | PropertyKey::StringLiteral(_)
        | PropertyKey::NumericLiteral(_)
        | PropertyKey::BigIntLiteral(_)
        | PropertyKey::BooleanLiteral(_)
        | PropertyKey::NullLiteral(_)
        | PropertyKey::RegExpLiteral(_) => {
            ParamInfo::Name(key.span().source_text(source_text).to_string())
        }
        _ => ParamInfo::Undefined,
    }
}

/// Port of `getPropertiesFromPropertySignature`.
fn properties_from_signature(signature: &TSSignature) -> ParamInfo {
    match signature {
        TSSignature::TSPropertySignature(prop) => {
            if let Some(TSType::TSTypeLiteral(literal)) =
                prop.type_annotation.as_ref().map(|annotation| &annotation.type_annotation)
            {
                return ParamInfo::List(
                    key_name(&prop.key),
                    literal.members.iter().map(properties_from_signature).collect(),
                );
            }
            key_name(&prop.key).map_or(ParamInfo::Undefined, ParamInfo::Name)
        }
        TSSignature::TSMethodSignature(method) => {
            key_name(&method.key).map_or(ParamInfo::Undefined, ParamInfo::Name)
        }
        _ => ParamInfo::Undefined,
    }
}

/// The `TSTypeLiteral` branch of `getParamName`, if the annotation is a type literal.
fn type_literal_param(
    type_annotation: Option<&TSTypeAnnotation>,
    name: Option<String>,
    annotation_param_name: Option<String>,
) -> Option<ParamInfo> {
    let TSType::TSTypeLiteral(literal) = &type_annotation?.type_annotation else {
        return None;
    };
    let properties = literal.members.iter().map(properties_from_signature).collect::<Vec<_>>();
    let mut flattened = flatten_roots(&properties, "");
    flattened.annotation_param_name = annotation_param_name;
    Some(ParamInfo::Flattened(name, flattened))
}

fn rest_name(rest: &BindingRestElement) -> RestName {
    match &rest.argument {
        BindingPattern::BindingIdentifier(ident) => RestName::Name(ident.name.to_string()),
        BindingPattern::ArrayPattern(array) => RestName::Elements(
            array
                .elements
                .iter()
                .map(|element| match element.as_binding_pattern() {
                    Some(BindingPattern::BindingIdentifier(ident)) => Some(ident.name.to_string()),
                    _ => None,
                })
                .chain(array.rest.iter().map(|_| None))
                .collect(),
        ),
        _ => RestName::Undefined,
    }
}

struct ParamNameCollector<'s> {
    check_default_objects: bool,
    source_text: &'s str,
}

impl ParamNameCollector<'_> {
    /// `getParamName` for top-level parameters (identifiers and patterns).
    fn pattern(&self, pattern: &BindingPattern) -> ParamInfo {
        match pattern {
            BindingPattern::BindingIdentifier(ident) => ParamInfo::Name(ident.name.to_string()),
            BindingPattern::ObjectPattern(object) => {
                let mut roots = object
                    .properties
                    .iter()
                    .map(|prop| self.property(prop, true))
                    .collect::<Vec<_>>();
                if let Some(rest) = &object.rest {
                    roots.push(ParamInfo::Object {
                        name: rest_name(rest),
                        rest_element: true,
                        is_rest_property: true,
                    });
                }
                ParamInfo::Flattened(None, flatten_roots(&roots, ""))
            }
            BindingPattern::ArrayPattern(array) => {
                let roots = array
                    .elements
                    .iter()
                    .map(|_| false)
                    .chain(array.rest.iter().map(|_| true))
                    .enumerate()
                    .map(|(idx, rest_element)| ParamInfo::Object {
                        name: RestName::Name(format!("\"{idx}\"")),
                        rest_element,
                        is_rest_property: false,
                    })
                    .collect::<Vec<_>>();
                ParamInfo::Flattened(None, flatten_roots(&roots, ""))
            }
            BindingPattern::AssignmentPattern(assign) => self.pattern(&assign.left),
        }
    }

    /// Array elements of a destructured property: `{ name: index, restElement }`
    fn indexed_elements(elements: usize, has_rest: bool) -> Vec<ParamInfo> {
        std::iter::repeat_n(false, elements)
            .chain(has_rest.then_some(true))
            .enumerate()
            .map(|(idx, rest_element)| ParamInfo::Object {
                name: RestName::Name(idx.to_string()),
                rest_element,
                is_rest_property: false,
            })
            .collect()
    }

    fn object_properties(
        &self,
        properties: &[BindingProperty],
        rest: Option<&BindingRestElement>,
        is_property: bool,
    ) -> Vec<ParamInfo> {
        properties
            .iter()
            .map(|prop| self.property(prop, is_property))
            .chain(rest.map(|rest| ParamInfo::Object {
                name: rest_name(rest),
                rest_element: true,
                is_rest_property: is_property,
            }))
            .collect()
    }

    /// `getParamName` for a destructured `Property`.
    fn property(&self, prop: &BindingProperty, is_property: bool) -> ParamInfo {
        let name = || key_name(&prop.key);
        match &prop.value {
            BindingPattern::ArrayPattern(array) => {
                return ParamInfo::List(
                    name(),
                    Self::indexed_elements(array.elements.len(), array.rest.is_some()),
                );
            }
            BindingPattern::ObjectPattern(object) => {
                return ParamInfo::List(
                    name(),
                    self.object_properties(&object.properties, object.rest.as_deref(), is_property),
                );
            }
            BindingPattern::AssignmentPattern(assign) => match &assign.left {
                BindingPattern::ArrayPattern(array) => {
                    return ParamInfo::List(
                        name(),
                        Self::indexed_elements(array.elements.len(), array.rest.is_some()),
                    );
                }
                BindingPattern::BindingIdentifier(_) => {
                    if self.check_default_objects
                        && let Expression::ObjectExpression(object) = &assign.right
                    {
                        return ParamInfo::List(
                            name(),
                            object
                                .properties
                                .iter()
                                .map(|prop| match prop {
                                    ObjectPropertyKind::ObjectProperty(prop) => {
                                        key_name_or_raw(&prop.key, self.source_text)
                                    }
                                    ObjectPropertyKind::MethodProperty(prop) => {
                                        key_name_or_raw(&prop.key, self.source_text)
                                    }
                                    ObjectPropertyKind::SpreadProperty(_) => ParamInfo::Undefined,
                                })
                                .collect(),
                        );
                    }
                }
                BindingPattern::ObjectPattern(object) => {
                    return ParamInfo::List(
                        name(),
                        self.object_properties(
                            &object.properties,
                            object.rest.as_deref(),
                            is_property,
                        ),
                    );
                }
                BindingPattern::AssignmentPattern(_) => {}
            },
            BindingPattern::BindingIdentifier(_) => {}
        }

        key_name_or_raw(&prop.key, self.source_text)
    }
}

/// Port of `getFunctionParameterNames`.
/// TypeScript's `this` parameter is a separate node in oxc, but a positional parameter in ESTree.
fn get_function_parameter_names(
    this_param: Option<&TSThisParameter>,
    params: &FormalParameters,
    check_default_objects: bool,
    source_text: &str,
) -> Vec<ParamInfo> {
    let collector = ParamNameCollector { check_default_objects, source_text };

    let this_param = this_param.map(|this_param| {
        type_literal_param(
            this_param.type_annotation.as_deref(),
            Some("this".to_string()),
            Some("this".to_string()),
        )
        .unwrap_or_else(|| ParamInfo::Name("this".to_string()))
    });

    let items = params.items.iter().map(|param| {
        let ident_name = match &param.pattern {
            BindingPattern::BindingIdentifier(ident) => Some(ident.name.to_string()),
            _ => None,
        };
        // A param with an initializer is an `AssignmentPattern` in ESTree, without its own `name`
        let annotation_param_name =
            if param.initializer.is_none() { ident_name.clone() } else { None };
        type_literal_param(param.type_annotation.as_deref(), ident_name, annotation_param_name)
            .unwrap_or_else(|| collector.pattern(&param.pattern))
    });

    let rest = params.rest.iter().map(|rest| ParamInfo::Object {
        name: rest_name(&rest.rest),
        rest_element: true,
        is_rest_property: false,
    });

    this_param.into_iter().chain(items).chain(rest).collect()
}

/// Port of `getSimpleParameterName`.
fn simple_parameter_name(param: &ParamInfo) -> Option<&str> {
    match param {
        ParamInfo::Name(name) | ParamInfo::Object { name: RestName::Name(name), .. } => Some(name),
        _ => None,
    }
}

fn is_this(param: &ParamInfo) -> bool {
    matches!(param, ParamInfo::Name(name) if name == "this")
}

/// Port of `dropPathSegmentQuotes`: `.'x'` or `."x"` to `.x`
fn drop_path_segment_quotes(path: &str) -> String {
    let mut result = String::with_capacity(path.len());
    let mut rest = path;
    while let Some(dot) = rest.find('.') {
        result.push_str(&rest[..=dot]);
        rest = &rest[dot + 1..];
        let Some(quote) = rest.chars().next().filter(|c| *c == '\'' || *c == '"') else {
            continue;
        };
        // Greedy like `(.*)\1`: the last matching quote
        if let Some(end) = rest[1..].rfind(quote) {
            result.push_str(&rest[1..=end]);
            rest = &rest[end + 2..];
        }
    }
    result.push_str(rest);
    result
}

fn compare_paths(name: &str, other: &str) -> bool {
    other == name || drop_path_segment_quotes(other) == drop_path_segment_quotes(name)
}

fn path_does_not_begin_with(name: &str, other: &str) -> bool {
    !name.starts_with(other)
        && !drop_path_segment_quotes(name).starts_with(&drop_path_segment_quotes(other))
}

/// A `@param` tag, as `comment-parser` would see it.
struct ParamTag<'a> {
    /// Index of the tag among all tags of the block
    index: usize,
    name: &'a str,
    name_span: Option<Span>,
    r#type: &'a str,
    /// Line of the tag, counted from the `/**` line
    line: usize,
    label: Span,
}

/// One value of the expected names list of the mismatch message
enum ExpectedName<'n> {
    Name(&'n str),
    Undefined,
    Rest(&'n RestName),
}

impl ExpectedName<'_> {
    /// JS `String(value)`
    fn to_js_string(&self) -> Option<String> {
        match self {
            Self::Name(name) => Some((*name).to_string()),
            Self::Undefined => None,
            Self::Rest(_) => Some("[object Object]".to_string()),
        }
    }

    fn to_message_part(&self) -> String {
        match self {
            Self::Name(name) => (*name).to_string(),
            Self::Undefined => String::new(),
            Self::Rest(name) => format!("...{}", name.to_js_string()),
        }
    }
}

enum Fix {
    None,
    RemoveTag(usize),
    Rename(Span, String),
    Reorder(usize, Vec<usize>),
}

struct Checker<'a, 'c> {
    jsdoc: &'c JSDoc<'a>,
    target: &'c str,
    ctx: &'c LintContext<'a>,
    /// Start of `/**`
    comment_start: u32,
    param_tags: Vec<ParamTag<'a>>,
}

impl<'a, 'c> Checker<'a, 'c> {
    fn new(jsdoc: &'c JSDoc<'a>, target: &'c str, ctx: &'c LintContext<'a>) -> Self {
        let comment_start = jsdoc.span.start - 3;
        let source_text = ctx.source_text();

        let param_tags = jsdoc
            .tags()
            .iter()
            .enumerate()
            .filter(|(_, tag)| tag.kind.parsed() == target)
            .map(|(index, tag)| {
                let (type_part, name_part, _) = tag.type_name_comment();
                // `comment-parser` only reads the type and name on the tag line
                let on_tag_line = |span: Span| {
                    !source_text[tag.kind.span.end as usize..span.start as usize].contains('\n')
                };
                let type_part = type_part.filter(|part| on_tag_line(part.span));
                let name_part = name_part.filter(|part| on_tag_line(part.span));
                let line = source_text[comment_start as usize..tag.kind.span.start as usize]
                    .matches('\n')
                    .count();
                ParamTag {
                    index,
                    name: name_part.map_or("", |part| part.parsed()),
                    name_span: name_part.map(|part| part.span),
                    r#type: type_part.map_or("", |part| part.parsed()),
                    line,
                    label: tag.kind.span.merge(name_part.map_or(tag.kind.span, |part| part.span)),
                }
            })
            .collect();

        Self { jsdoc, target, ctx, comment_start, param_tags }
    }

    /// Content span of the given line of the comment, counted from the `/**` line
    fn line_span(&self, line: usize) -> Span {
        let comment_end = self.jsdoc.span.end + 2;
        let text = &self.ctx.source_text()[self.comment_start as usize..comment_end as usize];
        let mut start = 0;
        for (idx, segment) in text.split_inclusive('\n').enumerate() {
            let end = start + segment.len();
            if idx == line || end == text.len() {
                let content = &text[start..end];
                let leading = content.len() - content.trim_start().len();
                let trimmed_len = content.trim().len();
                #[expect(clippy::cast_possible_truncation)]
                return Span::sized(
                    self.comment_start + (start + leading) as u32,
                    trimmed_len as u32,
                );
            }
            start = end;
        }
        Span::new(self.comment_start, comment_end)
    }

    /// Line ranges covered by each tag of the block (the tag line and its continuation
    /// lines), or `None` when a tag does not start on its own line.
    fn tag_blocks(&self) -> Option<Vec<Span>> {
        let source_text = self.ctx.source_text();
        let line_start = |pos: u32| -> Option<u32> {
            let before = &source_text[self.comment_start as usize..pos as usize];
            let start = before.rfind('\n')? + 1;
            #[expect(clippy::cast_possible_truncation)]
            let start = self.comment_start + start as u32;
            let prefix = source_text[start as usize..pos as usize].trim();
            (prefix.is_empty() || prefix == "*").then_some(start)
        };

        let comment_end = self.jsdoc.span.end;
        let end_line_start = line_start(comment_end)
            .filter(|start| source_text[*start as usize..comment_end as usize].trim().is_empty())?;

        let starts = self
            .jsdoc
            .tags()
            .iter()
            .map(|tag| line_start(tag.kind.span.start))
            .collect::<Option<Vec<_>>>()?;

        Some(
            starts
                .iter()
                .enumerate()
                .map(|(idx, start)| {
                    Span::new(*start, starts.get(idx + 1).copied().unwrap_or(end_line_start))
                })
                .collect(),
        )
    }

    fn build_fix(&self, fixer: RuleFixer<'_, 'a>, fix: &Fix) -> RuleFix {
        match fix {
            Fix::None => fixer.noop(),
            Fix::RemoveTag(index) => {
                let Some(blocks) = self.tag_blocks() else { return fixer.noop() };
                fixer.delete_range(blocks[*index])
            }
            Fix::Rename(span, name) => fixer.replace(*span, name.clone()),
            Fix::Reorder(first, ordered) => {
                let Some(blocks) = self.tag_blocks() else { return fixer.noop() };
                let source_text = self.ctx.source_text();
                let replacement = ordered[*first..]
                    .iter()
                    .map(|index| blocks[*index].source_text(source_text))
                    .collect::<String>();
                fixer.replace(
                    Span::new(blocks[*first].start, blocks[blocks.len() - 1].end),
                    replacement,
                )
            }
        }
    }

    fn report(&self, message: String, label: Span) {
        self.ctx.diagnostic(OxcDiagnostic::warn(message).with_label(label));
    }

    /// `utils.reportJSDoc` with a fixer that is applied as a fix when `apply` is set,
    /// and offered as a suggestion when `suggest` is set.
    fn report_with_fix(
        &self,
        message: String,
        help: Option<String>,
        label: Span,
        fix: &Fix,
        apply: bool,
        suggest: bool,
    ) {
        let mut diagnostic = OxcDiagnostic::warn(message).with_label(label);
        if let Some(help) = help {
            diagnostic = diagnostic.with_help(help);
        }
        if apply {
            self.ctx.diagnostic_with_fix(diagnostic, |fixer| self.build_fix(fixer, fix));
        } else if suggest {
            self.ctx.diagnostic_with_suggestion(diagnostic, |fixer| self.build_fix(fixer, fix));
        } else {
            self.ctx.diagnostic(diagnostic);
        }
    }

    /// Port of `validateParameterNames`. Returns `true` when an error was reported.
    #[expect(clippy::too_many_lines)]
    fn validate_parameter_names(
        &self,
        rule: &CheckParamNamesInner,
        function_parameter_names: &[ParamInfo],
    ) -> bool {
        let config = &rule.config;
        let target = self.target;
        let param_tags = &self.param_tags;
        let non_nested =
            param_tags.iter().filter(|tag| !tag.name.contains('.')).collect::<Vec<_>>();
        let actual_param_names = non_nested.iter().map(|tag| tag.name).collect::<Vec<_>>();
        let documents_this = actual_param_names.contains(&"this");

        let simple_names = function_parameter_names
            .iter()
            .filter(|param| documents_this || !is_this(param))
            .map(simple_parameter_name)
            .collect::<Option<Vec<_>>>();
        let expected_param_names = simple_names.clone().unwrap_or_default();
        let same_param_names = simple_names.is_some() && {
            let mut actual = actual_param_names.clone();
            let mut expected = expected_param_names.clone();
            actual.sort_unstable();
            expected.sort_unstable();
            actual == expected
        };
        let is_bad_param_order = same_param_names
            && actual_param_names
                .iter()
                .enumerate()
                .any(|(idx, name)| expected_param_names.get(idx) != Some(name));
        let can_fix_param_order = param_tags.len() == non_nested.len()
            && actual_param_names.iter().collect::<FxHashSet<_>>().len()
                == actual_param_names.len();

        let mut dotted = 0;
        let mut this_offset: isize = 0;
        let get_param = |idx: isize| -> Option<&ParamInfo> {
            usize::try_from(idx).ok().and_then(|idx| function_parameter_names.get(idx))
        };

        for (index, tag) in param_tags.iter().enumerate() {
            let dupe = param_tags
                .iter()
                .enumerate()
                .find(|(idx, other)| other.name == tag.name && *idx != index)
                .map(|(_, other)| other);
            if let Some(dupe) = dupe
                && config.duplicate_params
            {
                self.report_with_fix(
                    format!("Duplicate @{target} \"{}\"", tag.name),
                    Some(format!("Remove the duplicate @{target} \"{}\".", tag.name)),
                    dupe.label,
                    &Fix::RemoveTag(dupe.index),
                    config.enable_fixer,
                    false,
                );
                return true;
            }

            if !config.duplicate_params
                && param_tags[..index].iter().any(|earlier| earlier.name == tag.name)
            {
                continue;
            }

            if tag.name.contains('.') {
                dotted += 1;
                continue;
            }

            #[expect(clippy::cast_possible_wrap)]
            let position = index as isize - dotted;
            let mut function_parameter_name = get_param(position + this_offset);
            if !documents_this && function_parameter_name.is_some_and(is_this) && tag.name != "this"
            {
                this_offset += 1;
                function_parameter_name = get_param(position + this_offset);
            }

            let Some(function_parameter_name) = function_parameter_name
                .filter(|param| !matches!(param, ParamInfo::Name(name) if name.is_empty()))
            else {
                if config.allow_extra_trailing_param_docs {
                    continue;
                }

                self.report_with_fix(
                    format!(
                        "@{target} \"{}\" does not match an existing function parameter.",
                        tag.name
                    ),
                    Some(format!("Remove the extra @{target} \"{}\".", tag.name)),
                    tag.label,
                    &Fix::RemoveTag(tag.index),
                    config.extra_params,
                    true,
                );
                return true;
            };

            if let ParamInfo::Object { name: RestName::Elements(names), .. } =
                function_parameter_name
            {
                let expected_name = names.get(index).and_then(Option::as_deref);
                if expected_name == Some(tag.name) {
                    this_offset -= 1;
                    continue;
                }
                self.report(
                    format!(
                        "Expected @{target} name to be \"{}\". Got \"{}\".",
                        expected_name.unwrap_or("undefined"),
                        tag.name
                    ),
                    tag.label,
                );
                return true;
            }

            if let ParamInfo::Flattened(parameter_name, flattened) = function_parameter_name {
                if !config.check_destructured {
                    continue;
                }
                if !tag.r#type.is_empty() && !rule.check_types_regex.is_match(tag.r#type) {
                    continue;
                }
                if self.validate_destructured(rule, tag, parameter_name.as_deref(), flattened) {
                    return true;
                }
                continue;
            }

            let func_param_name = match function_parameter_name {
                ParamInfo::Name(name) | ParamInfo::Object { name: RestName::Name(name), .. } => {
                    Some(name.as_str())
                }
                _ => None,
            };

            if func_param_name == Some(tag.name) {
                continue;
            }

            let expected_names = function_parameter_names
                .iter()
                .enumerate()
                .map(|(idx, item)| match item {
                    ParamInfo::Flattened(..) | ParamInfo::List(..) => actual_param_names
                        .get(idx)
                        .map_or(ExpectedName::Undefined, |name| ExpectedName::Name(name)),
                    ParamInfo::Name(name) => ExpectedName::Name(name),
                    ParamInfo::Object { name, .. } => ExpectedName::Rest(name),
                    ParamInfo::Undefined => ExpectedName::Undefined,
                })
                .filter(|item| documents_this || !matches!(item, ExpectedName::Name("this")))
                .collect::<Vec<_>>();
            let message = format!(
                "Expected @{target} names to be \"{}\". Got \"{}\".",
                expected_names
                    .iter()
                    .map(ExpectedName::to_message_part)
                    .collect::<Vec<_>>()
                    .join(", "),
                actual_param_names.join(", ")
            );

            if is_bad_param_order {
                if !config.bad_param_order {
                    return false;
                }

                let fix = if config.enable_fixer && can_fix_param_order {
                    let mut ordered = (0..self.jsdoc.tags().len()).collect::<Vec<_>>();
                    for (param_index, expected_name) in expected_param_names.iter().enumerate() {
                        if let Some(matching) =
                            non_nested.iter().find(|candidate| candidate.name == *expected_name)
                        {
                            ordered[non_nested[param_index].index] = matching.index;
                        }
                    }
                    let first_changed = actual_param_names
                        .iter()
                        .enumerate()
                        .position(|(idx, name)| expected_param_names.get(idx) != Some(name))
                        .map_or(0, |idx| non_nested[idx].index);
                    Fix::Reorder(first_changed, ordered)
                } else {
                    Fix::None
                };
                let apply = !matches!(fix, Fix::None);
                self.report_with_fix(
                    message,
                    Some(format!("Reorder the @{target} tags to match the function parameters.")),
                    tag.label,
                    &fix,
                    apply,
                    false,
                );
                return true;
            }

            // When `disableMissingParamChecks` is true tag names can be omitted.
            // Report when the tag names do not match the expected names or they are used out of order.
            if config.disable_missing_param_checks {
                let used_expected_names = expected_names
                    .iter()
                    .filter_map(ExpectedName::to_js_string)
                    .filter(|name| !name.is_empty() && actual_param_names.contains(&name.as_str()))
                    .collect::<Vec<_>>();
                let used_in_order = actual_param_names.iter().enumerate().all(|(idx, name)| {
                    used_expected_names.get(idx).is_some_and(|used| used == name)
                });
                if used_in_order {
                    return false;
                }
            }

            let new_name = func_param_name.unwrap_or("undefined").to_string();
            let help = format!("Rename @{target} \"{}\" to \"{new_name}\".", tag.name);
            let fix = tag.name_span.map_or(Fix::None, |span| Fix::Rename(span, new_name));
            let has_fix = !matches!(fix, Fix::None);
            self.report_with_fix(
                message,
                Some(help),
                tag.label,
                &fix,
                config.bad_param_names && has_fix,
                has_fix,
            );
            return true;
        }

        false
    }

    /// The destructured branch of `validateParameterNames`.
    fn validate_destructured(
        &self,
        rule: &CheckParamNamesInner,
        tag: &ParamTag<'a>,
        parameter_name: Option<&str>,
        flattened: &Flattened,
    ) -> bool {
        let config = &rule.config;
        let target = self.target;
        let param_tags = &self.param_tags;

        if let Some(annotation_param_name) = &flattened.annotation_param_name
            && tag.name != annotation_param_name
        {
            self.report(
                format!(
                    "@{target} \"{}\" does not match parameter name \"{annotation_param_name}\"",
                    tag.name
                ),
                tag.label,
            );
        }

        let tag_name = parameter_name.unwrap_or(tag.name);
        let properties = &flattened.names;
        let expected_names =
            properties.iter().map(|name| format!("{tag_name}.{name}")).collect::<Vec<_>>();
        let actual_names = param_tags.iter().map(|tag| tag.name).collect::<Vec<_>>();

        let mut missing_properties = vec![];
        let mut not_checking_names: Vec<&str> = vec![];

        for (idx, name) in expected_names.iter().enumerate() {
            if not_checking_names.iter().any(|not_checking| name.starts_with(not_checking)) {
                continue;
            }

            match actual_names.iter().position(|actual| compare_paths(name, actual)) {
                None => {
                    if !config.check_rest_property
                        && flattened.rests.get(idx).copied().unwrap_or_default()
                    {
                        continue;
                    }
                    let missing_index = actual_names
                        .iter()
                        .position(|actual| path_does_not_begin_with(name, actual))
                        .unwrap_or(actual_names.len());
                    let line = (tag.line + missing_index).saturating_sub(1);
                    missing_properties.push((name, if line == 0 { 1 } else { line }));
                }
                Some(actual_idx) => {
                    let actual_type = param_tags[actual_idx].r#type;
                    if !actual_type.is_empty() && !rule.check_types_regex.is_match(actual_type) {
                        not_checking_names.push(name);
                    }
                }
            }
        }

        let has_missing = !missing_properties.is_empty();
        for (name, line) in missing_properties {
            self.report(format!("Missing @{target} \"{name}\""), self.line_span(line));
        }

        if !flattened.has_property_rest || config.check_rest_property {
            let prefix = format!("{}.", tag.name);
            let extra_properties = param_tags
                .iter()
                .filter(|param_tag| {
                    let name = param_tag.name;
                    name.starts_with(&prefix)
                        && !expected_names.iter().any(|expected| compare_paths(name, expected))
                        && !compare_paths(name, tag.name)
                        && (!config.disable_extra_property_reporting
                            || properties
                                .iter()
                                .any(|prop| prop.split('.').count() + 1 >= name.split('.').count()))
                })
                .collect::<Vec<_>>();

            if !extra_properties.is_empty() {
                for extra in extra_properties {
                    self.report(
                        format!("@{target} \"{}\" does not exist on {}", extra.name, tag.name),
                        extra.label,
                    );
                }
                return true;
            }
        }

        has_missing
    }

    /// Port of `validateParameterNamesDeep`.
    fn validate_parameter_names_deep(&self) {
        let target = self.target;
        let mut last_real_parameter: Option<&str> = None;

        for tag in &self.param_tags {
            let name = tag.name;
            let Some(dot) = name.find('.') else {
                last_real_parameter = Some(name);
                continue;
            };

            let Some(last_real_parameter) = last_real_parameter.filter(|last| !last.is_empty())
            else {
                self.report(
                    format!(
                        "@{target} path declaration (\"{name}\") appears before any real parameter."
                    ),
                    tag.label,
                );
                return;
            };

            let root = &name[..dot];
            let root = root.strip_suffix("[]").unwrap_or(root);
            if root != last_real_parameter {
                self.report(
                    format!(
                        "@{target} path declaration (\"{name}\") root node name (\"{root}\") does not match previous real parameter name (\"{last_real_parameter}\")."
                    ),
                    tag.label,
                );
                return;
            }
        }
    }
}

#[test]
fn test() {
    use std::path::PathBuf;

    use crate::{
        fixer::FixKind,
        tester::{ExpectFixTestCase, Tester},
    };

    let pass = vec![
        (
            "\n          /**\n           * @param bar\n           * @param foo\n           */\n          function quux (foo, bar) {\n\n          }\n      ",
            Some(serde_json::json!([{"badParamOrder":false,"enableFixer":true}])),
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param foo\n           * @param foo\n           */\n          function quux (foo) {\n\n          }\n      ",
            Some(serde_json::json!([{"duplicateParams":false,"enableFixer":true}])),
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           *\n           */\n          function quux (foo) {\n\n          }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param foo\n           */\n          function quux (foo) {\n\n          }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param foo\n           * @param bar\n           */\n          function quux (foo, bar) {\n\n          }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param foo\n           * @param bar\n           */\n          function quux (foo, bar, baz) {\n\n          }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param foo\n           * @param foo.foo\n           * @param bar\n           */\n          function quux (foo, bar) {\n\n          }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param args\n           */\n          function quux (...args) {\n\n          }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param foo\n           * @param foo.a\n           * @param foo.b\n           */\n          function quux ({a, b}) {\n\n          }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param foo\n           * @param foo.a\n           * @param foo.b\n           */\n          function quux ({\"a\": A, b}) {\n\n          }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param foo\n           * @param foo.\"a\"\n           * @param foo.b\n           */\n          function quux ({a: A, b}) {\n\n          }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param foo\n           * @param foo.\"a-b\"\n           * @param foo.b\n           */\n          function quux ({\"a-b\": A, b}) {\n\n          }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param foo\n           * @param foo.bar\n           * @param foo.baz\n           * @param bar\n           */\n          function quux (foo, bar) {\n\n          }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * Assign the project to a list of employees.\n           * @param {object[]} employees - The employees who are responsible for the project.\n           * @param {string} employees[].name - The name of an employee.\n           * @param {string} employees[].department - The employee's department.\n           */\n          function assign (employees) {\n\n          };\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n        export class SomeClass {\n          /**\n           * @param property\n           */\n          constructor(private property: string) {}\n        }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.ts")),
        ),
        (
            "\n        export class SomeClass {\n          /**\n           * @param options\n           * @param options.foo\n           * @param options.bar\n           */\n          constructor(options: { foo: string, bar: string }) {}\n        }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.ts")),
        ),
        (
            "\n        export class SomeClass {\n          /**\n           * @param options\n           * @param options.foo\n           * @param options.bar\n           */\n          constructor({ foo, bar }: { foo: string, bar: string }) {}\n        }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.ts")),
        ),
        (
            "\n        export class SomeClass {\n          /**\n           * @param options\n           * @param options.foo\n           * @param options.bar\n           */\n          constructor({ foo, bar }: { foo: string, bar: string }) {}\n        }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.ts")),
        ),
        (
            "\n          /**\n           * @param {Error} error Exit code\n           * @param {number} [code = 1] Exit code\n           */\n          function quux (error, code = 1) {\n          };\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param foo\n           * @param bar\n           */\n          function quux (foo) {\n\n          }\n      ",
            Some(serde_json::json!([{"allowExtraTrailingParamDocs":true}])),
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param cfg\n           * @param cfg.foo\n           * @param baz\n           */\n          function quux ({foo}, baz) {\n\n          }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param cfg\n           * @param cfg.foo\n           * @param cfg2\n           */\n          function quux ({foo}, cfg2) {\n\n          }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param cfg\n           * @param cfg.foo\n           * @param baz\n           * @param baz.cfg\n           */\n          function quux ({foo}, {cfg}) {\n\n          }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n      /**\n       * @param options\n       * @param options.foo\n       */\n      function quux ({foo, ...extra}) {\n      }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param foo\n           * @param bar\n           */\n          function quux (foo, bar, ...extra) {\n\n          }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n      /**\n       * Converts an SVGRect into an object.\n       * @param {SVGRect} bbox - a SVGRect\n       */\n      const bboxToObj = function ({x, y, width, height}) {\n        return {x, y, width, height};\n      };\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n      /**\n      * Converts an SVGRect into an object.\n      * @param {object} bbox - a SVGRect\n      */\n      const bboxToObj = function ({x, y, width, height}) {\n        return {x, y, width, height};\n      };\n      ",
            Some(serde_json::json!([{"checkTypesPattern":"SVGRect"}])),
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n      class CSS {\n        /**\n         * Set one or more CSS properties for the set of matched elements.\n         *\n         * @param {Object} propertyObject - An object of property-value pairs to set.\n         */\n        setCssObject(propertyObject: {[key: string]: string | number}): void {\n        }\n      }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.ts")),
        ),
        (
            "\n      /**\n       * Logs a string.\n       *\n       * @param input - String to output.\n       */\n      export default function (input: {\n        [foo: string]: { a: string; b: string };\n      }): void {\n        input;\n      }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.ts")),
        ),
        (
            "\n      export class Thing {\n        foo: any;\n\n        /**\n         * @param {} C\n         */\n        constructor(C: { new (): any }) {\n          this.foo = new C();\n        }\n      }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.ts")),
        ),
        (
            "\n          /**\n           * @param foo\n           * @param root\n           */\n          function quux (foo, {bar}) {\n\n          }\n      ",
            Some(serde_json::json!([{"checkDestructured":false}])),
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n      class A {\n        /**\n         * Show a prompt.\n         * @param hideButton true if button should be hidden, false otherwise\n         * @param onHidden delegate to call when the prompt is hidden\n         */\n        public async showPrompt(hideButton: boolean, onHidden: {(): void}): Promise<void>\n        {\n        }\n      }\n",
            None,
            None,
            Some(PathBuf::from("check_param_names.ts")),
        ),
        (
            "\n      /**\n       * Description.\n       * @param {Object} options Options.\n       * @param {FooBar} options.foo foo description.\n       */\n      function quux ({ foo: { bar }}) {}\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n      /**\n       * Description.\n       * @param {FooBar} options\n       * @param {Object} options.foo\n       */\n      function quux ({ foo: { bar } }) {}\n      ",
            Some(serde_json::json!([{"checkTypesPattern":"FooBar"}])),
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n      /**\n       * Description.\n       * @param {Object} options\n       * @param {FooBar} options.foo\n       * @param {FooBar} options.baz\n       */\n      function quux ({ foo: { bar }, baz: { cfg } }) {}\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n      /**\n       * Item\n       *\n       * @param {object} props\n       * @param {object} props.data - case data\n       * @param {string} props.data.className - additional css class\n       * @param props.val\n       */\n      export default function Item({\n        data: {\n          className,\n        } = {},\n        val = 4\n      }) {\n      }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n      /**\n       * @param obj\n       * @param obj.data\n       * @param obj.data.\"0\"\n       * @param obj.data.\"1\"\n       * @param obj.data.\"2\"\n       * @param obj.defaulting\n       * @param obj.defaulting.\"0\"\n       * @param obj.defaulting.\"1\"\n       */\n      function Item({\n        data: [foo, bar, ...baz],\n        defaulting: [quux, xyz] = []\n      }) {\n      }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n      /**\n      * Returns a number.\n      * @param {Object} props Props.\n      * @param {Object} props.prop Prop.\n      * @param {string} props.prop.a String.\n      * @param {string} props.prop.b String.\n      * @return {number} A number.\n      */\n      export function testFn1 ({ prop = { a: 1, b: 2 } }) {\n      }\n      ",
            Some(serde_json::json!([{"useDefaultObjectProperties":true}])),
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param {object} root\n           * @param {object} root.cfg\n           * @param {string} root.cfg.foo\n           * @param {string} root.cfg.bar\n           * @param {object} root.cfg.extra\n           */\n          function quux ({cfg}) {\n\n          }\n      ",
            Some(serde_json::json!([{"disableExtraPropertyReporting":true}])),
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n      class A {\n          /**\n           * @param cfg\n           * @param cfg.abc\n           */\n          constructor({\n              [new.target.prop]: cX,\n              abc\n          }) {\n          }\n      }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.ts")),
        ),
        (
            "\n      /**\n       * @param root\n       * @param root.\"0\" Ignored\n       * @param root.\"1\" Our \"b\"\n       */\n      const foo = ([, b]) => b;\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n      /**\n       * @param arg1 This is the description for arg1.\n       */\n      function foo(this: void, arg1: number): void;\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.ts")),
        ),
        (
            "\n      declare global {\n        /**\n         * @param arg1 This is the number for foo.\n         */\n        function foo(this: void, arg1: number): void;\n      }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.ts")),
        ),
        (
            "\n      class A {\n        /**\n         * Helper function\n         * @param collisionFunc\n         */\n        public registerCustomPickup(\n          collisionFunc: (this: void, player: EntityPlayer) => boolean = () => true,\n        ): void {}\n       }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.ts")),
        ),
        (
            "\n      class A {\n        /**\n         * Helper function\n         * @param collisionFunc\n         */\n        @Exported\n        public registerCustomPickup(\n          collisionFunc: (this: void, player: EntityPlayer) => boolean = () => true,\n        ): void {}\n       }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.ts")),
        ),
        (
            "\n      declare global {\n        /**\n         * @param r Range is 0-1.\n         * @param g Range is 0-1.\n         * @param b Range is 0-1.\n         */\n        function Color(\n          this: void,\n          r: float,\n          g: float,\n          b: float,\n        ): Color;\n      }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.ts")),
        ),
        (
            "\n        /**\n         * @param this desc\n         * @param bar number to return\n         * @returns number returned back to caller\n         */\n        function foo(this: T, bar: number): number {\n          console.log(this.name);\n          return bar;\n        }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.ts")),
        ),
        (
            "\n        /**\n         * @param bar number to return\n         * @param this desc\n         * @returns number returned back to caller\n         */\n        function foo(this: T, bar: number): number {\n          console.log(this.name);\n          return bar;\n        }\n      ",
            Some(serde_json::json!([{"badParamOrder":false}])),
            None,
            Some(PathBuf::from("check_param_names.ts")),
        ),
        (
            "\n        /**\n         * Documentation\n         */\n        function quux (foo, bar) {\n        }\n      ",
            Some(serde_json::json!([{"disableMissingParamChecks":true}])),
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n        /**\n         * @param bar\n         * @param bar.baz\n         */\n        function quux (foo, bar) {\n        }\n      ",
            Some(serde_json::json!([{"disableMissingParamChecks":true}])),
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n        /**\n         * @param foo\n         */\n        function quux (foo, bar) {\n        }\n      ",
            Some(serde_json::json!([{"disableMissingParamChecks":true}])),
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n        /**\n         * @param type Type\n         * @param arg Arg\n         */\n        export function fn(...[type, arg]: FnArgs): void {\n          // ...\n        }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.ts")),
        ),
        (
            "\n        /**\n         * @param c c\n         * @param d d\n         */\n        const inner = (c: number, d: string): void => {\n          console.log(c);\n          console.log(d);\n        };\n      ",
            None,
            Some(serde_json::json!({"settings":{"jsdoc":{"contexts":["VariableDeclaration"]}}})),
            Some(PathBuf::from("check_param_names.ts")),
        ),
        (
            "\n        const emit = defineEmits<{\n          /**\n           * Fired when an editable field is submitted.\n           * @param index the index of the editable field\n           */\n          submitField: [index: number];\n        }>();\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.ts")),
        ),
    ];

    let fail = vec![
        (
            "\n          /**\n           * @param {string} first - First value.\n           * @param {string} third - Third value.\n           *   More details about the third value.\n           * @param {string} second - Second value.\n           *\n           * Trailing text for the second value.\n           */\n          function quux (first, second, third) {\n\n          }\n      ",
            Some(serde_json::json!([{"enableFixer":true}])),
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param bar number to return\n           * @param this desc\n           * @returns number returned back to caller\n           */\n          function foo(this: T, bar: number): number {\n            console.log(this.name);\n            return bar;\n          }\n      ",
            Some(serde_json::json!([{"enableFixer":true}])),
            None,
            Some(PathBuf::from("check_param_names.ts")),
        ),
        (
            "\n          /**\n           * @param foo\n           * @param extra\n           */\n          function quux (foo) {\n\n          }\n      ",
            Some(serde_json::json!([{"extraParams":true}])),
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param foo\n           * @param extra\n           */\n          function quux (foo) {\n\n          }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param {string} bar - A value.\n           */\n          function quux (foo) {\n\n          }\n      ",
            Some(serde_json::json!([{"badParamNames":true}])),
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param {string} bar - A value.\n           */\n          function quux (foo) {\n\n          }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param foo\n           * @param foo.value\n           * @param bar\n           */\n          function quux (bar, foo) {\n\n          }\n      ",
            Some(serde_json::json!([{"enableFixer":true}])),
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param Foo\n           */\n          function quux (foo = 'FOO') {\n\n          }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @arg Foo\n           */\n          function quux (foo = 'FOO') {\n\n          }\n      ",
            None,
            Some(serde_json::json!({"settings":{"jsdoc":{"tagNamePreference":{"param":"arg"}}}})),
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param Foo\n           */\n          function quux (foo) {\n\n          }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param Foo.Bar\n           */\n          function quux (foo) {\n\n          }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param foo\n           * @param Foo.Bar\n           */\n          function quux (foo) {\n\n          }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * Assign the project to a list of employees.\n           * @param {string} employees[].name - The name of an employee.\n           * @param {string} employees[].department - The employee's department.\n           */\n          function assign (employees) {\n\n          };\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * Assign the project to a list of employees.\n           * @param {string} employees[].name - The name of an employee.\n           * @param {string} employees[].name - The employee's department.\n           */\n          function assign (employees) {\n\n          };\n      ",
            Some(serde_json::json!([{"enableFixer":true}])),
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param foo\n           * @param foo.bar\n           * @param bar\n           */\n          function quux (bar, foo) {\n\n          }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param foo\n           * @param bar\n           */\n          function quux (foo) {\n\n          }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param foo\n           * @param foo\n           */\n          function quux (foo) {\n\n          }\n      ",
            Some(serde_json::json!([{"enableFixer":true}])),
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n      class bar {\n          /**\n           * @param foo\n           * @param foo\n           */\n          quux (foo) {\n\n          }\n      }\n      ",
            Some(serde_json::json!([{"enableFixer":true}])),
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param foo\n           * @param foo\n           */\n          function quux (foo, bar) {\n\n          }\n      ",
            Some(serde_json::json!([{"enableFixer":true}])),
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param foo\n           * @param foo\n           */\n          function quux (foo, foo) {\n\n          }\n      ",
            Some(serde_json::json!([{"enableFixer":true}])),
            None,
            Some(PathBuf::from("check_param_names.cjs")),
        ),
        (
            "\n          /**\n           * @param cfg\n           * @param cfg.foo\n           * @param cfg.foo\n           */\n          function quux ({foo}) {\n\n          }\n      ",
            Some(serde_json::json!([{"enableFixer":true}])),
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param cfg\n           * @param cfg.foo\n           * @param cfg.foo\n           */\n          function quux ({foo}) {\n\n          }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param cfg\n           * @param cfg.foo\n           */\n          function quux ({foo, bar}) {\n\n          }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param cfg\n           * @param cfg.foo\n           * @param [cfg.foo]\n           * @param baz\n           */\n          function quux ({foo}, baz) {\n\n          }\n      ",
            Some(serde_json::json!([{"enableFixer":true}])),
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param cfg\n           * @param cfg.foo\n           * @param [cfg.foo=\"with a default\"]\n           * @param baz\n           */\n          function quux ({foo, bar}, baz) {\n\n          }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param cfg\n           * @param cfg.foo\n           * @param [cfg.foo=\"with a default\"]\n           * @param baz\n           */\n          function quux ({foo}, baz) {\n\n          }\n      ",
            Some(serde_json::json!([{"enableFixer":true}])),
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param cfg\n           * @param [cfg.foo=\"with a default\"]\n           * @param baz\n           */\n          function quux ({foo, bar}, baz) {\n\n          }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param args\n           */\n          function quux ({a, b}) {\n\n          }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param args\n           */\n          function quux ({a, b} = {}) {\n\n          }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n        export class SomeClass {\n          /**\n           * @param prop\n           */\n          constructor(private property: string) {}\n        }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.ts")),
        ),
        (
            "\n        export class SomeClass {\n          /**\n           * @param prop\n           * @param prop.foo\n           */\n          constructor(prop: { foo: string, bar: string }) {}\n        }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.ts")),
        ),
        (
            "\n        export class SomeClass {\n          /**\n           * @param prop\n           * @param prop.foo\n           * @param prop.bar\n           */\n          constructor(options: { foo: string, bar: string }) {}\n        }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.ts")),
        ),
        (
            "\n        export class SomeClass {\n          /**\n           * @param options\n           * @param options.foo\n           * @param options.bar\n           */\n          constructor(options: { foo: string }) {}\n        }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.ts")),
        ),
        (
            "\n          /**\n           * @param foo\n           */\n          function quux (foo) {\n\n          }\n      ",
            None,
            Some(serde_json::json!({"settings":{"jsdoc":{"tagNamePreference":{"param":false}}}})),
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param {Error} error Exit code\n           * @param {number} [code = 1] Exit code\n           */\n          function quux (error, cde = 1) {\n          };\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param foo\n           */\n          function quux ([a, b] = []) {\n\n          }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n      /**\n       * @param options\n       * @param options.foo\n       */\n      function quux ({foo, ...extra}) {\n      }\n      ",
            Some(serde_json::json!([{"checkRestProperty":true}])),
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param cfg\n           * @param cfg.foo\n           * @param cfg.bar\n           * @param cfg.extra\n           */\n          function quux ({foo, ...extra}) {\n\n          }\n      ",
            Some(serde_json::json!([{"checkRestProperty":true}])),
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n      /**\n       * Converts an SVGRect into an object.\n       * @param {SVGRect} bbox - a SVGRect\n       */\n      const bboxToObj = function ({x, y, width, height}) {\n        return {x, y, width, height};\n      };\n      ",
            Some(serde_json::json!([{"checkTypesPattern":"SVGRect"}])),
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n      /**\n       * Converts an SVGRect into an object.\n       * @param {object} bbox - a SVGRect\n       */\n      const bboxToObj = function ({x, y, width, height}) {\n        return {x, y, width, height};\n      };\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n      module.exports = class GraphQL {\n        /**\n         * @param fetchOptions\n         * @param cacheKey\n         */\n        fetch = ({ url, ...options }, cacheKey) => {\n        }\n      };\n      ",
            Some(serde_json::json!([{"checkRestProperty":true}])),
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n      /**\n       * Testing\n       *\n       * @param options\n       * @param options.one One\n       * @param options.two Two\n       * @param options.four Four\n       */\n      function testingEslint(options: {\n        one: string;\n        two: string;\n        three: string;\n      }): string {\n        return one + two + three;\n      }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.ts")),
        ),
        (
            "\n          /**\n           *\n           */\n          function quux() {\n\n          }\n      ",
            None,
            Some(
                serde_json::json!({"settings":{"jsdoc":{"structuredTags":{"see":{"name":false,"required":["name"]}}}}}),
            ),
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param root\n           * @param foo\n           */\n          function quux ({foo, bar}, baz) {\n\n          }\n      ",
            Some(serde_json::json!([{"checkDestructured":false}])),
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n      /**\n       * Description.\n       * @param {Object} options\n       * @param {FooBar} foo\n       */\n      function quux ({ foo: { bar } }) {}\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n      /**\n       * Description.\n       * @param {Object} options\n       * @param options.foo\n       */\n      function quux ({ foo: { bar } }) {}\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n      /**\n       * Description.\n       * @param {object} options Options.\n       * @param {object} options.foo A description.\n       * @param {object} options.foo.bar\n       */\n      function foo({ foo: { bar: { baz } }}) {}\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n      /**\n      * Returns a number.\n      * @param {Object} props Props.\n      * @param {Object} props.prop Prop.\n      * @param {string} props.prop.a String.\n      * @param {string} props.prop.b String.\n      * @return {number} A number.\n      */\n      export function testFn1 ({ prop = { a: 1, b: 2 } }) {\n      }\n      ",
            Some(serde_json::json!([{"useDefaultObjectProperties":false}])),
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param {object} cfg\n           * @param {string} cfg.foo\n           * @param {string} cfg.bar\n           * @param {object} cfg.extra\n           */\n          function quux ({foo}) {\n\n          }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param {object} cfg\n           * @param {string} cfg.foo\n           * @param {string} cfg.bar\n           * @param {object} cfg.extra\n           */\n          function quux ({foo}) {\n\n          }\n      ",
            Some(serde_json::json!([{"disableExtraPropertyReporting":true}])),
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param {object} root\n           * @param {object} root.cfg\n           * @param {object} root.cfg.a\n           * @param {string} root.cfg.a.foo\n           * @param {string} root.cfg.a.bar\n           * @param {object} root.cfg.a.extra\n           */\n          function quux ({cfg: {a: {foo}}}) {\n\n          }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param {object} root\n           * @param {object} root.cfg\n           * @param {object} root.cfg.a\n           * @param {string} root.cfg.a.foo\n           * @param {string} root.cfg.a.bar\n           * @param {object} root.cfg.a.extra\n           */\n          function quux ({cfg: {a: {foo}}}) {\n\n          }\n      ",
            Some(serde_json::json!([{"disableExtraPropertyReporting":true}])),
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param {object} root\n           * @param {object} root.cfg\n           * @param {string} root.cfg.foo\n           * @param {string} root.cfg.bar\n           * @param {object} root.cfg.extra\n           */\n          function quux ({cfg}) {\n\n          }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param foo\n           * @param foo\n           *   on another line\n           */\n          function quux (foo) {\n\n          }\n      ",
            Some(serde_json::json!([{"enableFixer":true}])),
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n      /**\n       * @param barr This is the description of bar. Oops, we misspelled \"bar\" as \"barr\".\n       */\n      declare function foo(bar: number)\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.ts")),
        ),
        (
            "\n        /**\n         * @param foo\n         * @param foo.bar\n         */\n        function quux (bar, foo) {\n        }\n      ",
            Some(serde_json::json!([{"disableMissingParamChecks":false}])),
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n        /**\n         * @param foo\n         */\n        function quux (bar, baz) {\n        }\n      ",
            Some(serde_json::json!([{"disableMissingParamChecks":true}])),
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n        /**\n         * @param bar\n         * @param foo\n         */\n        function quux (foo, bar) {\n        }\n      ",
            Some(serde_json::json!([{"disableMissingParamChecks":true}])),
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n        /**\n         * @param foo\n         * @param bar\n         */\n        function quux (foo) {\n        }\n      ",
            Some(serde_json::json!([{"disableMissingParamChecks":true}])),
            None,
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n        export interface B {\n            /**\n             * @param paramA Something something\n             */\n            methodB(paramB: string): void\n        };\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.ts")),
        ),
        (
            "\n        interface A {\n          /**\n           * @param params Values for the placeholders\n           */\n          getText(key: string, ...params: string[]): string\n        }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.ts")),
        ),
        (
            "\n        /**\n         * @param arg Arg\n         */\n        export function fn(...[type, arg]: FnArgs): void {\n          // ...\n        }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.ts")),
        ),
        (
            "\n        interface Foo {\n          /** @param wrongNameA ... */\n          method(name1: string): void\n          /** @param wrongNameB ... */\n          arrow: (name2: string) => void\n        }\n      ",
            None,
            None,
            Some(PathBuf::from("check_param_names.ts")),
        ),
    ];

    let fix = vec![
        (
            "\n          /**\n           * @param {string} first - First value.\n           * @param {string} third - Third value.\n           *   More details about the third value.\n           * @param {string} second - Second value.\n           *\n           * Trailing text for the second value.\n           */\n          function quux (first, second, third) {\n\n          }\n      ",
            "\n          /**\n           * @param {string} first - First value.\n           * @param {string} second - Second value.\n           *\n           * Trailing text for the second value.\n           * @param {string} third - Third value.\n           *   More details about the third value.\n           */\n          function quux (first, second, third) {\n\n          }\n      ",
            Some(serde_json::json!([{"enableFixer":true}])),
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param bar number to return\n           * @param this desc\n           * @returns number returned back to caller\n           */\n          function foo(this: T, bar: number): number {\n            console.log(this.name);\n            return bar;\n          }\n      ",
            "\n          /**\n           * @param this desc\n           * @param bar number to return\n           * @returns number returned back to caller\n           */\n          function foo(this: T, bar: number): number {\n            console.log(this.name);\n            return bar;\n          }\n      ",
            Some(serde_json::json!([{"enableFixer":true}])),
            Some(PathBuf::from("check_param_names.ts")),
        ),
        (
            "\n          /**\n           * @param foo\n           * @param extra\n           */\n          function quux (foo) {\n\n          }\n      ",
            "\n          /**\n           * @param foo\n           */\n          function quux (foo) {\n\n          }\n      ",
            Some(serde_json::json!([{"extraParams":true}])),
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param {string} bar - A value.\n           */\n          function quux (foo) {\n\n          }\n      ",
            "\n          /**\n           * @param {string} foo - A value.\n           */\n          function quux (foo) {\n\n          }\n      ",
            Some(serde_json::json!([{"badParamNames":true}])),
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * Assign the project to a list of employees.\n           * @param {string} employees[].name - The name of an employee.\n           * @param {string} employees[].name - The employee's department.\n           */\n          function assign (employees) {\n\n          };\n      ",
            "\n          /**\n           * Assign the project to a list of employees.\n           * @param {string} employees[].name - The name of an employee.\n           */\n          function assign (employees) {\n\n          };\n      ",
            Some(serde_json::json!([{"enableFixer":true}])),
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param foo\n           * @param foo\n           */\n          function quux (foo) {\n\n          }\n      ",
            "\n          /**\n           * @param foo\n           */\n          function quux (foo) {\n\n          }\n      ",
            Some(serde_json::json!([{"enableFixer":true}])),
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n      class bar {\n          /**\n           * @param foo\n           * @param foo\n           */\n          quux (foo) {\n\n          }\n      }\n      ",
            "\n      class bar {\n          /**\n           * @param foo\n           */\n          quux (foo) {\n\n          }\n      }\n      ",
            Some(serde_json::json!([{"enableFixer":true}])),
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param foo\n           * @param foo\n           */\n          function quux (foo, bar) {\n\n          }\n      ",
            "\n          /**\n           * @param foo\n           */\n          function quux (foo, bar) {\n\n          }\n      ",
            Some(serde_json::json!([{"enableFixer":true}])),
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param foo\n           * @param foo\n           */\n          function quux (foo, foo) {\n\n          }\n      ",
            "\n          /**\n           * @param foo\n           */\n          function quux (foo, foo) {\n\n          }\n      ",
            Some(serde_json::json!([{"enableFixer":true}])),
            Some(PathBuf::from("check_param_names.cjs")),
        ),
        (
            "\n          /**\n           * @param cfg\n           * @param cfg.foo\n           * @param cfg.foo\n           */\n          function quux ({foo}) {\n\n          }\n      ",
            "\n          /**\n           * @param cfg\n           * @param cfg.foo\n           */\n          function quux ({foo}) {\n\n          }\n      ",
            Some(serde_json::json!([{"enableFixer":true}])),
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param cfg\n           * @param cfg.foo\n           * @param [cfg.foo]\n           * @param baz\n           */\n          function quux ({foo}, baz) {\n\n          }\n      ",
            "\n          /**\n           * @param cfg\n           * @param cfg.foo\n           * @param baz\n           */\n          function quux ({foo}, baz) {\n\n          }\n      ",
            Some(serde_json::json!([{"enableFixer":true}])),
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param cfg\n           * @param cfg.foo\n           * @param [cfg.foo=\"with a default\"]\n           * @param baz\n           */\n          function quux ({foo}, baz) {\n\n          }\n      ",
            "\n          /**\n           * @param cfg\n           * @param cfg.foo\n           * @param baz\n           */\n          function quux ({foo}, baz) {\n\n          }\n      ",
            Some(serde_json::json!([{"enableFixer":true}])),
            Some(PathBuf::from("check_param_names.js")),
        ),
        (
            "\n          /**\n           * @param foo\n           * @param foo\n           *   on another line\n           */\n          function quux (foo) {\n\n          }\n      ",
            "\n          /**\n           * @param foo\n           */\n          function quux (foo) {\n\n          }\n      ",
            Some(serde_json::json!([{"enableFixer":true}])),
            Some(PathBuf::from("check_param_names.js")),
        ),
    ];

    // `eslint-plugin-jsdoc` invalid cases without `output`: no autofix may change the code.
    let no_fix = vec![
        (
            "\n          /**\n           * @param foo\n           * @param extra\n           */\n          function quux (foo) {\n\n          }\n      ",
            "\n          /**\n           * @param foo\n           * @param extra\n           */\n          function quux (foo) {\n\n          }\n      ",
            None,
            Some(PathBuf::from("check_param_names.js")),
            None,
            FixKind::Fix,
        ),
        (
            "\n          /**\n           * @param {string} bar - A value.\n           */\n          function quux (foo) {\n\n          }\n      ",
            "\n          /**\n           * @param {string} bar - A value.\n           */\n          function quux (foo) {\n\n          }\n      ",
            None,
            Some(PathBuf::from("check_param_names.js")),
            None,
            FixKind::Fix,
        ),
        (
            "\n          /**\n           * @param foo\n           * @param foo.value\n           * @param bar\n           */\n          function quux (bar, foo) {\n\n          }\n      ",
            "\n          /**\n           * @param foo\n           * @param foo.value\n           * @param bar\n           */\n          function quux (bar, foo) {\n\n          }\n      ",
            Some(serde_json::json!([{"enableFixer":true}])),
            Some(PathBuf::from("check_param_names.js")),
            None,
            FixKind::Fix,
        ),
        (
            "\n          /**\n           * @param Foo\n           */\n          function quux (foo = 'FOO') {\n\n          }\n      ",
            "\n          /**\n           * @param Foo\n           */\n          function quux (foo = 'FOO') {\n\n          }\n      ",
            None,
            Some(PathBuf::from("check_param_names.js")),
            None,
            FixKind::Fix,
        ),
        (
            "\n          /**\n           * @arg Foo\n           */\n          function quux (foo = 'FOO') {\n\n          }\n      ",
            "\n          /**\n           * @arg Foo\n           */\n          function quux (foo = 'FOO') {\n\n          }\n      ",
            None,
            Some(PathBuf::from("check_param_names.js")),
            Some(serde_json::json!({"settings":{"jsdoc":{"tagNamePreference":{"param":"arg"}}}})),
            FixKind::Fix,
        ),
        (
            "\n          /**\n           * @param Foo\n           */\n          function quux (foo) {\n\n          }\n      ",
            "\n          /**\n           * @param Foo\n           */\n          function quux (foo) {\n\n          }\n      ",
            None,
            Some(PathBuf::from("check_param_names.js")),
            None,
            FixKind::Fix,
        ),
        (
            "\n          /**\n           * @param Foo.Bar\n           */\n          function quux (foo) {\n\n          }\n      ",
            "\n          /**\n           * @param Foo.Bar\n           */\n          function quux (foo) {\n\n          }\n      ",
            None,
            Some(PathBuf::from("check_param_names.js")),
            None,
            FixKind::Fix,
        ),
        (
            "\n          /**\n           * @param foo\n           * @param Foo.Bar\n           */\n          function quux (foo) {\n\n          }\n      ",
            "\n          /**\n           * @param foo\n           * @param Foo.Bar\n           */\n          function quux (foo) {\n\n          }\n      ",
            None,
            Some(PathBuf::from("check_param_names.js")),
            None,
            FixKind::Fix,
        ),
        (
            "\n          /**\n           * Assign the project to a list of employees.\n           * @param {string} employees[].name - The name of an employee.\n           * @param {string} employees[].department - The employee's department.\n           */\n          function assign (employees) {\n\n          };\n      ",
            "\n          /**\n           * Assign the project to a list of employees.\n           * @param {string} employees[].name - The name of an employee.\n           * @param {string} employees[].department - The employee's department.\n           */\n          function assign (employees) {\n\n          };\n      ",
            None,
            Some(PathBuf::from("check_param_names.js")),
            None,
            FixKind::Fix,
        ),
        (
            "\n          /**\n           * @param foo\n           * @param foo.bar\n           * @param bar\n           */\n          function quux (bar, foo) {\n\n          }\n      ",
            "\n          /**\n           * @param foo\n           * @param foo.bar\n           * @param bar\n           */\n          function quux (bar, foo) {\n\n          }\n      ",
            None,
            Some(PathBuf::from("check_param_names.js")),
            None,
            FixKind::Fix,
        ),
        (
            "\n          /**\n           * @param foo\n           * @param bar\n           */\n          function quux (foo) {\n\n          }\n      ",
            "\n          /**\n           * @param foo\n           * @param bar\n           */\n          function quux (foo) {\n\n          }\n      ",
            None,
            Some(PathBuf::from("check_param_names.js")),
            None,
            FixKind::Fix,
        ),
        (
            "\n          /**\n           * @param cfg\n           * @param cfg.foo\n           * @param cfg.foo\n           */\n          function quux ({foo}) {\n\n          }\n      ",
            "\n          /**\n           * @param cfg\n           * @param cfg.foo\n           * @param cfg.foo\n           */\n          function quux ({foo}) {\n\n          }\n      ",
            None,
            Some(PathBuf::from("check_param_names.js")),
            None,
            FixKind::Fix,
        ),
        (
            "\n          /**\n           * @param cfg\n           * @param cfg.foo\n           */\n          function quux ({foo, bar}) {\n\n          }\n      ",
            "\n          /**\n           * @param cfg\n           * @param cfg.foo\n           */\n          function quux ({foo, bar}) {\n\n          }\n      ",
            None,
            Some(PathBuf::from("check_param_names.js")),
            None,
            FixKind::Fix,
        ),
        (
            "\n          /**\n           * @param cfg\n           * @param cfg.foo\n           * @param [cfg.foo=\"with a default\"]\n           * @param baz\n           */\n          function quux ({foo, bar}, baz) {\n\n          }\n      ",
            "\n          /**\n           * @param cfg\n           * @param cfg.foo\n           * @param [cfg.foo=\"with a default\"]\n           * @param baz\n           */\n          function quux ({foo, bar}, baz) {\n\n          }\n      ",
            None,
            Some(PathBuf::from("check_param_names.js")),
            None,
            FixKind::Fix,
        ),
        (
            "\n          /**\n           * @param cfg\n           * @param [cfg.foo=\"with a default\"]\n           * @param baz\n           */\n          function quux ({foo, bar}, baz) {\n\n          }\n      ",
            "\n          /**\n           * @param cfg\n           * @param [cfg.foo=\"with a default\"]\n           * @param baz\n           */\n          function quux ({foo, bar}, baz) {\n\n          }\n      ",
            None,
            Some(PathBuf::from("check_param_names.js")),
            None,
            FixKind::Fix,
        ),
        (
            "\n          /**\n           * @param args\n           */\n          function quux ({a, b}) {\n\n          }\n      ",
            "\n          /**\n           * @param args\n           */\n          function quux ({a, b}) {\n\n          }\n      ",
            None,
            Some(PathBuf::from("check_param_names.js")),
            None,
            FixKind::Fix,
        ),
        (
            "\n          /**\n           * @param args\n           */\n          function quux ({a, b} = {}) {\n\n          }\n      ",
            "\n          /**\n           * @param args\n           */\n          function quux ({a, b} = {}) {\n\n          }\n      ",
            None,
            Some(PathBuf::from("check_param_names.js")),
            None,
            FixKind::Fix,
        ),
        (
            "\n        export class SomeClass {\n          /**\n           * @param prop\n           */\n          constructor(private property: string) {}\n        }\n      ",
            "\n        export class SomeClass {\n          /**\n           * @param prop\n           */\n          constructor(private property: string) {}\n        }\n      ",
            None,
            Some(PathBuf::from("check_param_names.ts")),
            None,
            FixKind::Fix,
        ),
        (
            "\n        export class SomeClass {\n          /**\n           * @param prop\n           * @param prop.foo\n           */\n          constructor(prop: { foo: string, bar: string }) {}\n        }\n      ",
            "\n        export class SomeClass {\n          /**\n           * @param prop\n           * @param prop.foo\n           */\n          constructor(prop: { foo: string, bar: string }) {}\n        }\n      ",
            None,
            Some(PathBuf::from("check_param_names.ts")),
            None,
            FixKind::Fix,
        ),
        (
            "\n        export class SomeClass {\n          /**\n           * @param prop\n           * @param prop.foo\n           * @param prop.bar\n           */\n          constructor(options: { foo: string, bar: string }) {}\n        }\n      ",
            "\n        export class SomeClass {\n          /**\n           * @param prop\n           * @param prop.foo\n           * @param prop.bar\n           */\n          constructor(options: { foo: string, bar: string }) {}\n        }\n      ",
            None,
            Some(PathBuf::from("check_param_names.ts")),
            None,
            FixKind::Fix,
        ),
        (
            "\n        export class SomeClass {\n          /**\n           * @param options\n           * @param options.foo\n           * @param options.bar\n           */\n          constructor(options: { foo: string }) {}\n        }\n      ",
            "\n        export class SomeClass {\n          /**\n           * @param options\n           * @param options.foo\n           * @param options.bar\n           */\n          constructor(options: { foo: string }) {}\n        }\n      ",
            None,
            Some(PathBuf::from("check_param_names.ts")),
            None,
            FixKind::Fix,
        ),
        (
            "\n          /**\n           * @param foo\n           */\n          function quux (foo) {\n\n          }\n      ",
            "\n          /**\n           * @param foo\n           */\n          function quux (foo) {\n\n          }\n      ",
            None,
            Some(PathBuf::from("check_param_names.js")),
            Some(serde_json::json!({"settings":{"jsdoc":{"tagNamePreference":{"param":false}}}})),
            FixKind::Fix,
        ),
        (
            "\n          /**\n           * @param {Error} error Exit code\n           * @param {number} [code = 1] Exit code\n           */\n          function quux (error, cde = 1) {\n          };\n      ",
            "\n          /**\n           * @param {Error} error Exit code\n           * @param {number} [code = 1] Exit code\n           */\n          function quux (error, cde = 1) {\n          };\n      ",
            None,
            Some(PathBuf::from("check_param_names.js")),
            None,
            FixKind::Fix,
        ),
        (
            "\n          /**\n           * @param foo\n           */\n          function quux ([a, b] = []) {\n\n          }\n      ",
            "\n          /**\n           * @param foo\n           */\n          function quux ([a, b] = []) {\n\n          }\n      ",
            None,
            Some(PathBuf::from("check_param_names.js")),
            None,
            FixKind::Fix,
        ),
        (
            "\n      /**\n       * @param options\n       * @param options.foo\n       */\n      function quux ({foo, ...extra}) {\n      }\n      ",
            "\n      /**\n       * @param options\n       * @param options.foo\n       */\n      function quux ({foo, ...extra}) {\n      }\n      ",
            Some(serde_json::json!([{"checkRestProperty":true}])),
            Some(PathBuf::from("check_param_names.js")),
            None,
            FixKind::Fix,
        ),
        (
            "\n          /**\n           * @param cfg\n           * @param cfg.foo\n           * @param cfg.bar\n           * @param cfg.extra\n           */\n          function quux ({foo, ...extra}) {\n\n          }\n      ",
            "\n          /**\n           * @param cfg\n           * @param cfg.foo\n           * @param cfg.bar\n           * @param cfg.extra\n           */\n          function quux ({foo, ...extra}) {\n\n          }\n      ",
            Some(serde_json::json!([{"checkRestProperty":true}])),
            Some(PathBuf::from("check_param_names.js")),
            None,
            FixKind::Fix,
        ),
        (
            "\n      /**\n       * Converts an SVGRect into an object.\n       * @param {SVGRect} bbox - a SVGRect\n       */\n      const bboxToObj = function ({x, y, width, height}) {\n        return {x, y, width, height};\n      };\n      ",
            "\n      /**\n       * Converts an SVGRect into an object.\n       * @param {SVGRect} bbox - a SVGRect\n       */\n      const bboxToObj = function ({x, y, width, height}) {\n        return {x, y, width, height};\n      };\n      ",
            Some(serde_json::json!([{"checkTypesPattern":"SVGRect"}])),
            Some(PathBuf::from("check_param_names.js")),
            None,
            FixKind::Fix,
        ),
        (
            "\n      /**\n       * Converts an SVGRect into an object.\n       * @param {object} bbox - a SVGRect\n       */\n      const bboxToObj = function ({x, y, width, height}) {\n        return {x, y, width, height};\n      };\n      ",
            "\n      /**\n       * Converts an SVGRect into an object.\n       * @param {object} bbox - a SVGRect\n       */\n      const bboxToObj = function ({x, y, width, height}) {\n        return {x, y, width, height};\n      };\n      ",
            None,
            Some(PathBuf::from("check_param_names.js")),
            None,
            FixKind::Fix,
        ),
        (
            "\n      module.exports = class GraphQL {\n        /**\n         * @param fetchOptions\n         * @param cacheKey\n         */\n        fetch = ({ url, ...options }, cacheKey) => {\n        }\n      };\n      ",
            "\n      module.exports = class GraphQL {\n        /**\n         * @param fetchOptions\n         * @param cacheKey\n         */\n        fetch = ({ url, ...options }, cacheKey) => {\n        }\n      };\n      ",
            Some(serde_json::json!([{"checkRestProperty":true}])),
            Some(PathBuf::from("check_param_names.js")),
            None,
            FixKind::Fix,
        ),
        (
            "\n      /**\n       * Testing\n       *\n       * @param options\n       * @param options.one One\n       * @param options.two Two\n       * @param options.four Four\n       */\n      function testingEslint(options: {\n        one: string;\n        two: string;\n        three: string;\n      }): string {\n        return one + two + three;\n      }\n      ",
            "\n      /**\n       * Testing\n       *\n       * @param options\n       * @param options.one One\n       * @param options.two Two\n       * @param options.four Four\n       */\n      function testingEslint(options: {\n        one: string;\n        two: string;\n        three: string;\n      }): string {\n        return one + two + three;\n      }\n      ",
            None,
            Some(PathBuf::from("check_param_names.ts")),
            None,
            FixKind::Fix,
        ),
        (
            "\n          /**\n           *\n           */\n          function quux() {\n\n          }\n      ",
            "\n          /**\n           *\n           */\n          function quux() {\n\n          }\n      ",
            None,
            Some(PathBuf::from("check_param_names.js")),
            Some(
                serde_json::json!({"settings":{"jsdoc":{"structuredTags":{"see":{"name":false,"required":["name"]}}}}}),
            ),
            FixKind::Fix,
        ),
        (
            "\n          /**\n           * @param root\n           * @param foo\n           */\n          function quux ({foo, bar}, baz) {\n\n          }\n      ",
            "\n          /**\n           * @param root\n           * @param foo\n           */\n          function quux ({foo, bar}, baz) {\n\n          }\n      ",
            Some(serde_json::json!([{"checkDestructured":false}])),
            Some(PathBuf::from("check_param_names.js")),
            None,
            FixKind::Fix,
        ),
        (
            "\n      /**\n       * Description.\n       * @param {Object} options\n       * @param {FooBar} foo\n       */\n      function quux ({ foo: { bar } }) {}\n      ",
            "\n      /**\n       * Description.\n       * @param {Object} options\n       * @param {FooBar} foo\n       */\n      function quux ({ foo: { bar } }) {}\n      ",
            None,
            Some(PathBuf::from("check_param_names.js")),
            None,
            FixKind::Fix,
        ),
        (
            "\n      /**\n       * Description.\n       * @param {Object} options\n       * @param options.foo\n       */\n      function quux ({ foo: { bar } }) {}\n      ",
            "\n      /**\n       * Description.\n       * @param {Object} options\n       * @param options.foo\n       */\n      function quux ({ foo: { bar } }) {}\n      ",
            None,
            Some(PathBuf::from("check_param_names.js")),
            None,
            FixKind::Fix,
        ),
        (
            "\n      /**\n       * Description.\n       * @param {object} options Options.\n       * @param {object} options.foo A description.\n       * @param {object} options.foo.bar\n       */\n      function foo({ foo: { bar: { baz } }}) {}\n      ",
            "\n      /**\n       * Description.\n       * @param {object} options Options.\n       * @param {object} options.foo A description.\n       * @param {object} options.foo.bar\n       */\n      function foo({ foo: { bar: { baz } }}) {}\n      ",
            None,
            Some(PathBuf::from("check_param_names.js")),
            None,
            FixKind::Fix,
        ),
        (
            "\n      /**\n      * Returns a number.\n      * @param {Object} props Props.\n      * @param {Object} props.prop Prop.\n      * @param {string} props.prop.a String.\n      * @param {string} props.prop.b String.\n      * @return {number} A number.\n      */\n      export function testFn1 ({ prop = { a: 1, b: 2 } }) {\n      }\n      ",
            "\n      /**\n      * Returns a number.\n      * @param {Object} props Props.\n      * @param {Object} props.prop Prop.\n      * @param {string} props.prop.a String.\n      * @param {string} props.prop.b String.\n      * @return {number} A number.\n      */\n      export function testFn1 ({ prop = { a: 1, b: 2 } }) {\n      }\n      ",
            Some(serde_json::json!([{"useDefaultObjectProperties":false}])),
            Some(PathBuf::from("check_param_names.js")),
            None,
            FixKind::Fix,
        ),
        (
            "\n          /**\n           * @param {object} cfg\n           * @param {string} cfg.foo\n           * @param {string} cfg.bar\n           * @param {object} cfg.extra\n           */\n          function quux ({foo}) {\n\n          }\n      ",
            "\n          /**\n           * @param {object} cfg\n           * @param {string} cfg.foo\n           * @param {string} cfg.bar\n           * @param {object} cfg.extra\n           */\n          function quux ({foo}) {\n\n          }\n      ",
            None,
            Some(PathBuf::from("check_param_names.js")),
            None,
            FixKind::Fix,
        ),
        (
            "\n          /**\n           * @param {object} cfg\n           * @param {string} cfg.foo\n           * @param {string} cfg.bar\n           * @param {object} cfg.extra\n           */\n          function quux ({foo}) {\n\n          }\n      ",
            "\n          /**\n           * @param {object} cfg\n           * @param {string} cfg.foo\n           * @param {string} cfg.bar\n           * @param {object} cfg.extra\n           */\n          function quux ({foo}) {\n\n          }\n      ",
            Some(serde_json::json!([{"disableExtraPropertyReporting":true}])),
            Some(PathBuf::from("check_param_names.js")),
            None,
            FixKind::Fix,
        ),
        (
            "\n          /**\n           * @param {object} root\n           * @param {object} root.cfg\n           * @param {object} root.cfg.a\n           * @param {string} root.cfg.a.foo\n           * @param {string} root.cfg.a.bar\n           * @param {object} root.cfg.a.extra\n           */\n          function quux ({cfg: {a: {foo}}}) {\n\n          }\n      ",
            "\n          /**\n           * @param {object} root\n           * @param {object} root.cfg\n           * @param {object} root.cfg.a\n           * @param {string} root.cfg.a.foo\n           * @param {string} root.cfg.a.bar\n           * @param {object} root.cfg.a.extra\n           */\n          function quux ({cfg: {a: {foo}}}) {\n\n          }\n      ",
            None,
            Some(PathBuf::from("check_param_names.js")),
            None,
            FixKind::Fix,
        ),
        (
            "\n          /**\n           * @param {object} root\n           * @param {object} root.cfg\n           * @param {object} root.cfg.a\n           * @param {string} root.cfg.a.foo\n           * @param {string} root.cfg.a.bar\n           * @param {object} root.cfg.a.extra\n           */\n          function quux ({cfg: {a: {foo}}}) {\n\n          }\n      ",
            "\n          /**\n           * @param {object} root\n           * @param {object} root.cfg\n           * @param {object} root.cfg.a\n           * @param {string} root.cfg.a.foo\n           * @param {string} root.cfg.a.bar\n           * @param {object} root.cfg.a.extra\n           */\n          function quux ({cfg: {a: {foo}}}) {\n\n          }\n      ",
            Some(serde_json::json!([{"disableExtraPropertyReporting":true}])),
            Some(PathBuf::from("check_param_names.js")),
            None,
            FixKind::Fix,
        ),
        (
            "\n          /**\n           * @param {object} root\n           * @param {object} root.cfg\n           * @param {string} root.cfg.foo\n           * @param {string} root.cfg.bar\n           * @param {object} root.cfg.extra\n           */\n          function quux ({cfg}) {\n\n          }\n      ",
            "\n          /**\n           * @param {object} root\n           * @param {object} root.cfg\n           * @param {string} root.cfg.foo\n           * @param {string} root.cfg.bar\n           * @param {object} root.cfg.extra\n           */\n          function quux ({cfg}) {\n\n          }\n      ",
            None,
            Some(PathBuf::from("check_param_names.js")),
            None,
            FixKind::Fix,
        ),
        (
            "\n      /**\n       * @param barr This is the description of bar. Oops, we misspelled \"bar\" as \"barr\".\n       */\n      declare function foo(bar: number)\n      ",
            "\n      /**\n       * @param barr This is the description of bar. Oops, we misspelled \"bar\" as \"barr\".\n       */\n      declare function foo(bar: number)\n      ",
            None,
            Some(PathBuf::from("check_param_names.ts")),
            None,
            FixKind::Fix,
        ),
        (
            "\n        /**\n         * @param foo\n         * @param foo.bar\n         */\n        function quux (bar, foo) {\n        }\n      ",
            "\n        /**\n         * @param foo\n         * @param foo.bar\n         */\n        function quux (bar, foo) {\n        }\n      ",
            Some(serde_json::json!([{"disableMissingParamChecks":false}])),
            Some(PathBuf::from("check_param_names.js")),
            None,
            FixKind::Fix,
        ),
        (
            "\n        /**\n         * @param foo\n         */\n        function quux (bar, baz) {\n        }\n      ",
            "\n        /**\n         * @param foo\n         */\n        function quux (bar, baz) {\n        }\n      ",
            Some(serde_json::json!([{"disableMissingParamChecks":true}])),
            Some(PathBuf::from("check_param_names.js")),
            None,
            FixKind::Fix,
        ),
        (
            "\n        /**\n         * @param bar\n         * @param foo\n         */\n        function quux (foo, bar) {\n        }\n      ",
            "\n        /**\n         * @param bar\n         * @param foo\n         */\n        function quux (foo, bar) {\n        }\n      ",
            Some(serde_json::json!([{"disableMissingParamChecks":true}])),
            Some(PathBuf::from("check_param_names.js")),
            None,
            FixKind::Fix,
        ),
        (
            "\n        /**\n         * @param foo\n         * @param bar\n         */\n        function quux (foo) {\n        }\n      ",
            "\n        /**\n         * @param foo\n         * @param bar\n         */\n        function quux (foo) {\n        }\n      ",
            Some(serde_json::json!([{"disableMissingParamChecks":true}])),
            Some(PathBuf::from("check_param_names.js")),
            None,
            FixKind::Fix,
        ),
        (
            "\n        export interface B {\n            /**\n             * @param paramA Something something\n             */\n            methodB(paramB: string): void\n        };\n      ",
            "\n        export interface B {\n            /**\n             * @param paramA Something something\n             */\n            methodB(paramB: string): void\n        };\n      ",
            None,
            Some(PathBuf::from("check_param_names.ts")),
            None,
            FixKind::Fix,
        ),
        (
            "\n        interface A {\n          /**\n           * @param params Values for the placeholders\n           */\n          getText(key: string, ...params: string[]): string\n        }\n      ",
            "\n        interface A {\n          /**\n           * @param params Values for the placeholders\n           */\n          getText(key: string, ...params: string[]): string\n        }\n      ",
            None,
            Some(PathBuf::from("check_param_names.ts")),
            None,
            FixKind::Fix,
        ),
        (
            "\n        /**\n         * @param arg Arg\n         */\n        export function fn(...[type, arg]: FnArgs): void {\n          // ...\n        }\n      ",
            "\n        /**\n         * @param arg Arg\n         */\n        export function fn(...[type, arg]: FnArgs): void {\n          // ...\n        }\n      ",
            None,
            Some(PathBuf::from("check_param_names.ts")),
            None,
            FixKind::Fix,
        ),
        (
            "\n        interface Foo {\n          /** @param wrongNameA ... */\n          method(name1: string): void\n          /** @param wrongNameB ... */\n          arrow: (name2: string) => void\n        }\n      ",
            "\n        interface Foo {\n          /** @param wrongNameA ... */\n          method(name1: string): void\n          /** @param wrongNameB ... */\n          arrow: (name2: string) => void\n        }\n      ",
            None,
            Some(PathBuf::from("check_param_names.ts")),
            None,
            FixKind::Fix,
        ),
    ];

    let suggestions = vec![
        // Disabled: `eslint-plugin-jsdoc` also offers a suggestion when `extraParams`/
        // `badParamNames` make the change a fix; oxlint attaches one fix kind per diagnostic, and
        // `fix` covers this output.
        // (
        //     "\n          /**\n           * @param foo\n           * @param extra\n           */\n          function quux (foo) {\n\n          }\n      ",
        //     "\n          /**\n           * @param foo\n           */\n          function quux (foo) {\n\n          }\n      ",
        //     Some(serde_json::json!([{"extraParams":true}])),
        //     FixKind::Suggestion,
        // ),
        // (
        //     "\n          /**\n           * @param {string} bar - A value.\n           */\n          function quux (foo) {\n\n          }\n      ",
        //     "\n          /**\n           * @param {string} foo - A value.\n           */\n          function quux (foo) {\n\n          }\n      ",
        //     Some(serde_json::json!([{"badParamNames":true}])),
        //     FixKind::Suggestion,
        // ),
        (
            "\n          /**\n           * @param foo\n           * @param extra\n           */\n          function quux (foo) {\n\n          }\n      ",
            "\n          /**\n           * @param foo\n           */\n          function quux (foo) {\n\n          }\n      ",
            None,
            FixKind::Suggestion,
        ),
        (
            "\n          /**\n           * @param {string} bar - A value.\n           */\n          function quux (foo) {\n\n          }\n      ",
            "\n          /**\n           * @param {string} foo - A value.\n           */\n          function quux (foo) {\n\n          }\n      ",
            None,
            FixKind::Suggestion,
        ),
    ];

    let expect_fix = fix
        .into_iter()
        .map(ExpectFixTestCase::from)
        .chain(suggestions.into_iter().map(ExpectFixTestCase::from))
        .chain(no_fix.into_iter().map(ExpectFixTestCase::from))
        .collect::<Vec<_>>();

    Tester::new(CheckParamNames::NAME, CheckParamNames::PLUGIN, pass, fail)
        .expect_fix(expect_fix)
        .test_and_snapshot();
}
