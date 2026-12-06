use lazy_regex::Regex;
use rustc_hash::FxHashMap;
use schemars::JsonSchema;
use serde::Deserialize;

use std::{borrow::Cow, collections::VecDeque};

use oxc_ast::{
    AstKind,
    ast::{
        ArrayPattern, BindingPattern, BindingProperty, Expression, FormalParameters,
        MethodDefinitionKind, ObjectPattern, PropertyKey, TSSignature, TSType,
    },
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::{AstNode, JSDoc, NodeId};
use oxc_span::{GetSpan, Span};

use crate::{
    context::LintContext,
    rule::Rule,
    utils::{
        deserialize_regex, get_function_nearest_jsdoc_node, should_ignore_as_avoid,
        should_ignore_as_class_avoid, should_ignore_as_internal, should_ignore_as_private,
    },
};

fn require_param_diagnostic(tag_name: &str, param_name: &str, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!("Missing JSDoc @{tag_name} \"{param_name}\" declaration."))
        .with_help(format!("Add a `@{tag_name} {param_name}` tag."))
        .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct RequireParam(Box<RequireParamConfig>);

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
struct RequireParamConfig {
    /// List of JSDoc tags that exempt functions from `@param` checking.
    #[serde(default = "default_exempted_by")]
    exempted_by: Vec<String>,
    /// Whether to check constructor methods. Defaults to `true`.
    check_constructors: bool,
    /// Whether to check getter methods. Defaults to `false`.
    check_getters: bool,
    /// Whether to check setter methods. Defaults to `false`.
    check_setters: bool,
    /// Whether to check destructured parameters when you have code like
    /// `function doSomething({ a, b }) { ... }`. Because there is no named
    /// parameter in this example, when this option is `true` you must
    /// have a `@param` tag that corresponds to `{a, b}`.
    check_destructured_roots: bool,
    /// Whether to check destructured parameters.
    check_destructured: bool,
    /// Whether to check rest properties.
    check_rest_property: bool,
    /// Set to `false` to skip a rest parameter and any destructured parameter that contains a
    /// rest element. Defaults to `true`.
    enable_rest_element_fixer: bool,
    /// Whether to add the missing `@param` tags when fixing. Defaults to `true`.
    enable_fixer: bool,
    /// Whether to add the missing `@param` tags of destructured roots that were named
    /// automatically from `unnamedRootBase`. Defaults to `true`.
    enable_root_fixer: bool,
    /// Names for undocumented destructured roots, used in messages and fixes. With a single name,
    /// roots are numbered from `autoIncrementBase` (`root0`, `root1`, ...). With several names, they
    /// are used in order and the last one is numbered. Defaults to `["root"]`.
    #[serde(default = "default_unnamed_root_base")]
    unnamed_root_base: Vec<String>,
    /// The number that `unnamedRootBase` names start from. Defaults to `0`.
    auto_increment_base: u32,
    /// Regex pattern to match types that exempt parameters from checking.
    #[serde(default = "default_check_types_pattern", deserialize_with = "deserialize_regex")]
    #[schemars(with = "String", default = "default_check_types_pattern_str")]
    check_types_pattern: Regex,
    /// Set to `true` if you wish to expect documentation of properties on objects supplied as default values. Defaults to `false`.
    use_default_object_properties: bool,
    /// Set to `true` to ignore reporting when all params are missing. Defaults to `false`.
    ignore_when_all_params_missing: bool,
    /// Set if you wish TypeScript interfaces to exempt checks for the existence of `@param`'s.
    /// Will check for a type defining the function itself (on a variable declaration) or if there is a single destructured object with a type. Defaults to `false`.
    interface_exempts_params_check: bool,
}

impl Default for RequireParamConfig {
    fn default() -> Self {
        Self {
            exempted_by: default_exempted_by(),
            check_constructors: true,
            check_getters: false,
            check_setters: false,
            check_destructured_roots: true,
            check_destructured: true,
            check_rest_property: false,
            enable_rest_element_fixer: true,
            enable_fixer: true,
            enable_root_fixer: true,
            unnamed_root_base: default_unnamed_root_base(),
            auto_increment_base: 0,
            check_types_pattern: default_check_types_pattern(),
            ignore_when_all_params_missing: false,
            interface_exempts_params_check: false,
            use_default_object_properties: false,
        }
    }
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Requires that all function parameters are documented with JSDoc `@param` tags.
    ///
    /// ### Why is this bad?
    ///
    /// The rule is aimed at enforcing code quality and maintainability by requiring
    /// that all function parameters are documented.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// /** @param foo */
    /// function quux (foo, bar) {}
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// /** @param foo */
    /// function quux (foo) {}
    /// ```
    RequireParam,
    jsdoc,
    pedantic,
    recommended,
    conditional_fix,
    config = RequireParamConfig,
    version = "0.4.3",
    short_description =
        "Requires that all function parameters are documented with JSDoc `@param` tags.",
);

impl Rule for RequireParam {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        let Some(value) = value.as_array().and_then(|arr| arr.first()) else {
            return Ok(Self::default());
        };
        serde_json::from_value(value.clone()).map(|config| Self(Box::new(config)))
    }

    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let params = match node.kind() {
            AstKind::Function(func) if !func.is_typescript_syntax() => &func.params,
            AstKind::ArrowFunctionExpression(arrow_func) => &arrow_func.params,
            // If not a function, skip
            _ => return,
        };

        let config = &self.0;

        if config.interface_exempts_params_check && is_parent_fn_typed(node.id(), ctx) {
            return;
        }

        let Some(func_def_node) = get_function_nearest_jsdoc_node(node, ctx) else {
            return;
        };
        // If no JSDoc is found, skip
        let Some(jsdocs) = ctx.jsdoc().get_all_by_node(ctx.nodes(), func_def_node) else {
            return;
        };
        let Some(nearest_jsdoc) = jsdocs.last() else {
            return;
        };

        let settings = &ctx.settings().jsdoc;

        // If config disabled checking, skip
        if let AstKind::MethodDefinition(method_def) = func_def_node.kind() {
            match method_def.kind {
                MethodDefinitionKind::Get => {
                    if !config.check_getters {
                        return;
                    }
                }
                MethodDefinitionKind::Set => {
                    if !config.check_setters {
                        return;
                    }
                }
                MethodDefinitionKind::Constructor => {
                    if !config.check_constructors {
                        return;
                    }
                }
                MethodDefinitionKind::Method => {}
            }
        }

        // If there is a `@type` tag for this function, then `@param` is not required
        if jsdocs.iter().any(has_type_tag) {
            return;
        }

        // If JSDoc is found but safely ignored, skip
        if jsdocs
            .iter()
            .filter(|jsdoc| !should_ignore_as_avoid(jsdoc, settings, &config.exempted_by))
            .filter(|jsdoc| !should_ignore_as_private(jsdoc, settings))
            .filter(|jsdoc| !should_ignore_as_internal(jsdoc, settings))
            .count()
            == 0
            || should_ignore_as_class_avoid(func_def_node, ctx, settings)
        {
            return;
        }

        let function_params = get_function_parameter_names(
            params,
            config.use_default_object_properties,
            config.interface_exempts_params_check,
            ctx.source_text(),
        );
        if function_params.is_empty() {
            return;
        }

        // Like eslint-plugin-jsdoc, skip the check when `@param` is blocked by `tagNamePreference`.
        if settings.check_blocked_tag_name("param").is_some() {
            return;
        }
        let param_tag_name = settings.resolve_tag_name("param");
        // Collected JSDoc `@param` tags
        let jsdoc_params = collect_tags(jsdocs, param_tag_name);

        if config.ignore_when_all_params_missing && jsdoc_params.is_empty() {
            return;
        }

        let shallow_jsdoc_params =
            jsdoc_params.iter().filter(|tag| !tag.name.contains('.')).collect::<Vec<_>>();
        let check_types_regex = &config.check_types_pattern;

        let flattened_roots = flatten_function_params(&function_params);
        let mut param_index = FxHashMap::default();
        for (idx, name) in flattened_roots.iter().enumerate() {
            param_index.insert(drop_path_segment_quotes(name), idx);
        }
        let get_param_index =
            |name: &str| param_index.get(&drop_path_segment_quotes(name)).copied();
        let is_documented = |name: &str| jsdoc_params.iter().any(|tag| tag.name == name);

        let mut missing_tags: Vec<MissingTag> = vec![];
        let mut root_namer =
            RootNamer::new(config.unnamed_root_base.clone(), config.auto_increment_base);
        let (mut next_root_name, mut incremented) = root_namer.next_name();

        for (function_param_idx, function_param) in function_params.iter().enumerate() {
            match function_param {
                FunctionParam::Destructured(root, flattened) => {
                    let mut inc = false;
                    let root_name = if let Some(root) = root {
                        root.clone()
                    } else if let Some(matched) = shallow_jsdoc_params
                        .get(function_param_idx)
                        .filter(|matched| !matched.name.is_empty())
                    {
                        if !matched.r#type.is_empty() && !check_types_regex.is_match(matched.r#type)
                        {
                            continue;
                        }
                        matched.name.to_string()
                    } else {
                        inc = incremented;
                        next_root_name.clone()
                    };

                    (next_root_name, incremented) = root_namer.next_name();

                    if !config.enable_rest_element_fixer && flattened.has_rest_element {
                        continue;
                    }
                    if !config.check_destructured_roots {
                        continue;
                    }

                    let mut not_checking_names = vec![];
                    for (idx, param_name) in flattened.names.iter().enumerate() {
                        // Add the root if it is not documented and not already missing
                        if !is_documented(&root_name)
                            && !missing_tags.iter().any(|tag| tag.name == root_name)
                        {
                            match jsdoc_params.iter().position(|tag| tag.name.is_empty()) {
                                Some(empty_param_idx) => missing_tags.push(MissingTag {
                                    function_param_idx: Some(empty_param_idx),
                                    name: root_name.clone(),
                                    inc,
                                    remove: true,
                                    r#type: None,
                                }),
                                None => missing_tags.push(MissingTag {
                                    function_param_idx: get_param_index(&root_name)
                                        .or_else(|| get_param_index(param_name)),
                                    name: root_name.clone(),
                                    inc,
                                    remove: false,
                                    r#type: None,
                                }),
                            }
                        }

                        if !config.check_destructured {
                            continue;
                        }
                        if !config.check_rest_property && flattened.rests.get(idx) == Some(&true) {
                            continue;
                        }

                        let full_param_name = format!("{root_name}.{param_name}");
                        if let Some(not_checking) = jsdoc_params.iter().find(|tag| {
                            compare_paths(tag.name, &full_param_name)
                                && !tag.r#type.is_empty()
                                && !check_types_regex.is_match(tag.r#type)
                        }) {
                            not_checking_names.push(not_checking.name);
                        }
                        if not_checking_names.iter().any(|name| full_param_name.starts_with(name)) {
                            continue;
                        }

                        if !jsdoc_params.iter().any(|tag| compare_paths(tag.name, &full_param_name))
                        {
                            missing_tags.push(MissingTag {
                                function_param_idx: get_param_index(if root.is_some() {
                                    &full_param_name
                                } else {
                                    param_name
                                }),
                                name: full_param_name,
                                inc,
                                remove: false,
                                r#type: (flattened.has_rest_element
                                    && !flattened.has_property_rest)
                                    .then_some(REST_TYPE),
                            });
                        }
                    }
                }
                FunctionParam::Rest(name) => {
                    if !config.enable_rest_element_fixer {
                        continue;
                    }
                    if !is_documented(name) {
                        missing_tags.push(MissingTag {
                            function_param_idx: get_param_index(name),
                            name: name.clone(),
                            inc: false,
                            remove: false,
                            r#type: Some(REST_TYPE),
                        });
                    }
                }
                FunctionParam::Name(name) => {
                    if !is_documented(name) && name != "this" {
                        missing_tags.push(MissingTag {
                            function_param_idx: get_param_index(name),
                            name: name.clone(),
                            inc: false,
                            remove: false,
                            r#type: None,
                        });
                    }
                }
            }
        }

        if missing_tags.is_empty() {
            return;
        }

        // The span of the whole JSDoc comment, including `/**` and `*/`.
        let comment_span = Span::new(nearest_jsdoc.span.start - 3, nearest_jsdoc.span.end + 2);
        let fixed_comment = if config.enable_fixer {
            fix_missing_tags(
                nearest_jsdoc,
                comment_span,
                param_tag_name,
                &missing_tags,
                &flattened_roots,
                config.enable_root_fixer,
                ctx.source_text(),
            )
        } else {
            None
        };

        for (idx, missing_tag) in missing_tags.iter().enumerate() {
            let diagnostic =
                require_param_diagnostic(param_tag_name, &missing_tag.name, comment_span);
            // Every diagnostic shares one fix that adds all missing tags, so attach it once.
            match fixed_comment.as_ref().filter(|_| idx == 0) {
                Some(fixed_comment) => ctx.diagnostic_with_fix(diagnostic, |fixer| {
                    fixer.replace(comment_span, fixed_comment.clone())
                }),
                None => ctx.diagnostic(diagnostic),
            }
        }
    }
}

fn default_unnamed_root_base() -> Vec<String> {
    vec!["root".to_string()]
}

fn default_exempted_by() -> Vec<String> {
    vec!["inheritDoc".to_string(), "inheritdoc".to_string()]
}

const DEFAULT_CHECK_TYPES_PATTERN: &str =
    "^(?:[oO]bject|[aA]rray|PlainObject|Generic(?:Object|Array))$";

fn default_check_types_pattern_str() -> String {
    DEFAULT_CHECK_TYPES_PATTERN.to_string()
}

fn default_check_types_pattern() -> Regex {
    Regex::new(DEFAULT_CHECK_TYPES_PATTERN)
        .expect("default `checkTypesPattern` is a valid regex pattern")
}

struct JSDocParam<'a> {
    name: &'a str,
    r#type: &'a str,
}

fn collect_tags<'a>(jsdocs: &[JSDoc<'a>], resolved_param_tag_name: &str) -> Vec<JSDocParam<'a>> {
    let mut collected = vec![];

    for tag in jsdocs
        .iter()
        .flat_map(JSDoc::tags)
        .filter(|tag| tag.kind.parsed() == resolved_param_tag_name)
    {
        let (type_part, name_part, _) = tag.type_name_comment();
        let name = name_part.map_or("", |part| part.parsed());
        // thisParam is special, not collected as `FormalParameter`, should be ignored
        if name == "this" {
            continue;
        }

        collected.push(JSDocParam { name, r#type: type_part.map_or("", |part| part.parsed()) });
    }

    collected
}

/// Returns true if the JSDoc has a `@type` tag in it
fn has_type_tag(jsdoc: &JSDoc) -> bool {
    jsdoc.tags().iter().any(|tag| "type" == tag.kind.parsed())
}

fn is_parent_fn_typed(node_id: NodeId, ctx: &LintContext) -> bool {
    matches!(
        ctx.nodes().parent_node(node_id).kind(),
        AstKind::VariableDeclarator(var) if var.type_annotation.is_some()
    )
}

/// The type added for a missing rest element.
const REST_TYPE: &str = "{...any}";

/// A `@param` tag to add, as `eslint-plugin-jsdoc` collects it.
struct MissingTag {
    /// The index in the flattened function parameter names, or for `remove`, the index of the
    /// `@param` tag without a name that this tag replaces.
    function_param_idx: Option<usize>,
    name: String,
    /// Whether the name is a destructured root named from `unnamedRootBase` with a number.
    inc: bool,
    remove: bool,
    r#type: Option<&'static str>,
}

/// Names undocumented destructured roots from `unnamedRootBase` and `autoIncrementBase`.
struct RootNamer {
    roots: VecDeque<String>,
    idx: u32,
}

impl RootNamer {
    fn new(roots: Vec<String>, idx: u32) -> Self {
        Self { roots: roots.into(), idx }
    }

    /// Returns the next name, and whether it was numbered.
    fn next_name(&mut self) -> (String, bool) {
        if self.roots.len() <= 1 {
            let base = self.roots.front().map_or("undefined", String::as_str);
            let name = format!("{base}{}", self.idx);
            self.idx += 1;
            (name, true)
        } else {
            (self.roots.pop_front().unwrap_or_default(), false)
        }
    }
}

/// A name inside a destructured parameter, or a property of a type literal.
enum ParamItem {
    Name(String),
    /// An element of an array pattern, or a rest element.
    Element {
        name: String,
        is_rest_property: bool,
        rest_element: bool,
    },
    /// A property whose value is destructured itself, e.g. `foo` in `{ foo: { bar } }`.
    Nested(Option<String>, Vec<ParamItem>),
}

#[derive(Default)]
struct FlattenedRoots {
    names: Vec<String>,
    rests: Vec<bool>,
    has_rest_element: bool,
    has_property_rest: bool,
}

/// A function parameter, as `eslint-plugin-jsdoc` collects it.
enum FunctionParam {
    Name(String),
    /// A rest parameter, e.g. `...args`.
    Rest(String),
    /// A destructured parameter, or one annotated with a type literal.
    /// The root is the parameter name if it has one.
    Destructured(Option<String>, FlattenedRoots),
}

fn flatten_roots(items: &[ParamItem], root: &str) -> FlattenedRoots {
    let prefixed =
        |name: &str| if root.is_empty() { name.to_string() } else { format!("{root}.{name}") };
    let mut flattened = FlattenedRoots::default();
    for item in items {
        match item {
            ParamItem::Nested(key, children) => {
                let key = key.as_deref().map(prefixed);
                let inner = flatten_roots(children, key.as_deref().unwrap_or_default());
                flattened.has_rest_element |= inner.has_rest_element;
                flattened.has_property_rest |= inner.has_property_rest;
                flattened.names.extend(key);
                flattened.names.extend(inner.names.into_iter().filter(|name| !name.is_empty()));
                flattened.rests.push(false);
                flattened.rests.extend(inner.rests);
            }
            ParamItem::Element { name, is_rest_property, rest_element } => {
                flattened.has_property_rest |= is_rest_property;
                flattened.has_rest_element |= rest_element;
                flattened.rests.push(*is_rest_property);
                flattened.names.push(prefixed(name));
            }
            ParamItem::Name(name) => {
                flattened.rests.push(false);
                flattened.names.push(prefixed(name));
            }
        }
    }
    flattened
}

/// All parameter names in order, with destructured names prefixed by their root if it has one.
fn flatten_function_params(function_params: &[FunctionParam]) -> Vec<String> {
    let mut names = vec![];
    for function_param in function_params {
        match function_param {
            FunctionParam::Name(name) | FunctionParam::Rest(name) => names.push(name.clone()),
            FunctionParam::Destructured(root, flattened) => match root {
                Some(root) => {
                    names.push(root.clone());
                    names.extend(flattened.names.iter().map(|name| format!("{root}.{name}")));
                }
                None => names.extend(flattened.names.iter().cloned()),
            },
        }
    }
    names
}

fn get_function_parameter_names(
    params: &FormalParameters,
    check_default_objects: bool,
    ignore_interfaced_parameters: bool,
    source_text: &str,
) -> Vec<FunctionParam> {
    let mut function_params = params
        .items
        .iter()
        .map(|param| {
            get_param_name(
                &param.pattern,
                param.type_annotation.as_deref().map(|annotation| &annotation.type_annotation),
                param.initializer.is_some(),
                check_default_objects,
                ignore_interfaced_parameters,
                source_text,
            )
        })
        .collect::<Vec<_>>();

    if let Some(rest) = &params.rest {
        if ignore_interfaced_parameters && rest.type_annotation.is_some() {
            function_params.push(FunctionParam::Destructured(None, FlattenedRoots::default()));
        } else {
            function_params.push(FunctionParam::Rest(rest_name(&rest.rest.argument)));
        }
    }

    function_params
}

fn get_param_name(
    pattern: &BindingPattern,
    type_annotation: Option<&TSType>,
    has_default: bool,
    check_default_objects: bool,
    ignore_interfaced_parameters: bool,
    source_text: &str,
) -> FunctionParam {
    if let Some(type_annotation) = type_annotation {
        // A type on a parameter with a default value belongs to its left side
        if ignore_interfaced_parameters && !has_default {
            return FunctionParam::Destructured(None, FlattenedRoots::default());
        }
        if let TSType::TSTypeLiteral(type_literal) = type_annotation {
            let items =
                type_literal.members.iter().filter_map(property_signature_item).collect::<Vec<_>>();
            let root = match pattern {
                BindingPattern::BindingIdentifier(ident) => Some(ident.name.to_string()),
                _ => None,
            };
            return FunctionParam::Destructured(root, flatten_roots(&items, ""));
        }
    }

    match pattern {
        BindingPattern::BindingIdentifier(ident) => FunctionParam::Name(ident.name.to_string()),
        BindingPattern::ObjectPattern(object_pattern) => FunctionParam::Destructured(
            None,
            flatten_roots(&object_items(object_pattern, check_default_objects, source_text), ""),
        ),
        BindingPattern::ArrayPattern(array_pattern) => FunctionParam::Destructured(
            None,
            flatten_roots(&array_items(array_pattern, |idx| format!("\"{idx}\"")), ""),
        ),
        BindingPattern::AssignmentPattern(assignment_pattern) => get_param_name(
            &assignment_pattern.left,
            None,
            true,
            check_default_objects,
            ignore_interfaced_parameters,
            source_text,
        ),
    }
}

fn rest_name(argument: &BindingPattern) -> String {
    match argument {
        BindingPattern::BindingIdentifier(ident) => ident.name.to_string(),
        BindingPattern::ArrayPattern(array_pattern) => array_pattern
            .elements
            .iter()
            .filter_map(|element| match element.as_binding_pattern() {
                Some(BindingPattern::BindingIdentifier(ident)) => Some(ident.name.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join(","),
        _ => String::new(),
    }
}

fn property_signature_item(member: &TSSignature) -> Option<ParamItem> {
    let (key, type_annotation) = match member {
        TSSignature::TSPropertySignature(signature) => (&signature.key, &signature.type_annotation),
        TSSignature::TSMethodSignature(signature) => (&signature.key, &None),
        _ => return None,
    };
    let PropertyKey::StaticIdentifier(ident) = key else {
        return None;
    };
    let name = ident.name.to_string();
    match type_annotation.as_ref().map(|annotation| &annotation.type_annotation) {
        Some(TSType::TSTypeLiteral(type_literal)) => Some(ParamItem::Nested(
            Some(name),
            type_literal.members.iter().filter_map(property_signature_item).collect(),
        )),
        _ => Some(ParamItem::Name(name)),
    }
}

fn object_items(
    object_pattern: &ObjectPattern,
    check_default_objects: bool,
    source_text: &str,
) -> Vec<ParamItem> {
    let mut items = object_pattern
        .properties
        .iter()
        .filter_map(|property| property_item(property, check_default_objects, source_text))
        .collect::<Vec<_>>();
    if let Some(rest) = &object_pattern.rest {
        items.push(ParamItem::Element {
            name: rest_name(&rest.argument),
            is_rest_property: true,
            rest_element: true,
        });
    }
    items
}

fn array_items(array_pattern: &ArrayPattern, name: impl Fn(usize) -> String) -> Vec<ParamItem> {
    let mut items = (0..array_pattern.elements.len())
        .map(|idx| ParamItem::Element {
            name: name(idx),
            is_rest_property: false,
            rest_element: false,
        })
        .collect::<Vec<_>>();
    if array_pattern.rest.is_some() {
        items.push(ParamItem::Element {
            name: name(array_pattern.elements.len()),
            is_rest_property: false,
            rest_element: true,
        });
    }
    items
}

fn property_item(
    property: &BindingProperty,
    check_default_objects: bool,
    source_text: &str,
) -> Option<ParamItem> {
    let identifier_key = match &property.key {
        PropertyKey::StaticIdentifier(ident) => Some(ident.name.to_string()),
        PropertyKey::Identifier(ident) => Some(ident.name.to_string()),
        _ => None,
    };
    let value = match &property.value {
        BindingPattern::AssignmentPattern(assignment_pattern) => match &assignment_pattern.left {
            BindingPattern::BindingIdentifier(_) => {
                if check_default_objects
                    && let Expression::ObjectExpression(object) = &assignment_pattern.right
                {
                    return Some(ParamItem::Nested(
                        identifier_key,
                        object
                            .properties
                            .iter()
                            .filter_map(|property| {
                                key_name(property.key()?, source_text).map(ParamItem::Name)
                            })
                            .collect(),
                    ));
                }
                None
            }
            left => Some(left),
        },
        value => Some(value),
    };
    match value {
        Some(BindingPattern::ArrayPattern(array_pattern)) => Some(ParamItem::Nested(
            identifier_key,
            array_items(array_pattern, |idx| idx.to_string()),
        )),
        Some(BindingPattern::ObjectPattern(object_pattern)) => Some(ParamItem::Nested(
            identifier_key,
            object_items(object_pattern, check_default_objects, source_text),
        )),
        _ => key_name(&property.key, source_text).map(ParamItem::Name),
    }
}

fn key_name(key: &PropertyKey, source_text: &str) -> Option<String> {
    match key {
        PropertyKey::StaticIdentifier(ident) => Some(ident.name.to_string()),
        PropertyKey::Identifier(ident) => Some(ident.name.to_string()),
        PropertyKey::StaticStringLiteral(_) | PropertyKey::StaticNumericLiteral(_) => {
            Some(key.span().source_text(source_text).to_string())
        }
        _ => None,
    }
}

/// Drops quotes around path segments, e.g. `foo."bar"` to `foo.bar`.
fn drop_path_segment_quotes(name: &str) -> Cow<'_, str> {
    if !name.contains(".\"") && !name.contains(".'") {
        return Cow::Borrowed(name);
    }
    let mut result = String::with_capacity(name.len());
    let mut rest = name;
    while let Some(dot) = rest.find('.') {
        result.push_str(&rest[..=dot]);
        rest = &rest[dot + 1..];
        let Some(quote) = rest.chars().next().filter(|c| matches!(c, '"' | '\'')) else {
            continue;
        };
        let Some(close) = rest[1..].rfind(quote) else {
            continue;
        };
        result.push_str(&rest[1..=close]);
        rest = &rest[close + 2..];
    }
    result.push_str(rest);
    Cow::Owned(result)
}

fn compare_paths(a: &str, b: &str) -> bool {
    a == b || drop_path_segment_quotes(a) == drop_path_segment_quotes(b)
}

/// A line of a JSDoc comment while adding tags.
struct FixLine {
    text: String,
    /// The whitespace before the `*`, which new lines copy.
    start: String,
    /// The tag that starts on this line, e.g. `@param`.
    tag: Option<String>,
    /// Whether this line has the closing `*/`.
    end: bool,
}

/// A tag of a JSDoc comment while adding tags.
struct FixTag {
    tag: String,
    name: String,
    new_add: bool,
    /// Indexes into `FixComment::all_lines` of the lines that belong to this tag.
    lines: Vec<usize>,
}

struct FixComment {
    /// Every line, including the ones that were replaced.
    all_lines: Vec<FixLine>,
    /// The current lines, as indexes into `all_lines`.
    lines: Vec<usize>,
    tags: Vec<FixTag>,
}

impl FixComment {
    fn line(&self, idx: usize) -> &FixLine {
        &self.all_lines[self.lines[idx]]
    }

    fn insert(
        &mut self,
        tag_index: usize,
        source_index: usize,
        replace: bool,
        tag_name: &str,
        name: &str,
        r#type: Option<&str>,
    ) -> Option<()> {
        let start = self.all_lines[*self.lines.get(source_index)?].start.clone();
        let text = match r#type {
            Some(r#type) => format!("{start}* @{tag_name} {type} {name}"),
            None => format!("{start}* @{tag_name} {name}"),
        };
        self.all_lines.push(FixLine { text, start, tag: Some(format!("@{tag_name}")), end: false });
        let line = self.all_lines.len() - 1;
        let tag = FixTag {
            tag: tag_name.to_string(),
            name: name.to_string(),
            new_add: true,
            lines: vec![line],
        };

        let tag_index = tag_index.min(self.tags.len());
        if replace && tag_index < self.tags.len() {
            self.tags[tag_index] = tag;
        } else {
            self.tags.insert(tag_index, tag);
        }
        if replace {
            self.lines[source_index] = line;
        } else {
            self.lines.insert(source_index, line);
        }
        Some(())
    }
}

/// Adds the missing tags to the JSDoc comment the way `eslint-plugin-jsdoc` does,
/// and returns the new comment text if it changed.
fn fix_missing_tags(
    jsdoc: &JSDoc,
    comment_span: Span,
    tag_name: &str,
    missing_tags: &[MissingTag],
    flattened_roots: &[String],
    enable_root_fixer: bool,
    source_text: &str,
) -> Option<String> {
    let original = comment_span.source_text(source_text);
    let mut comment = parse_fix_comment(jsdoc, comment_span, tag_name, source_text);

    for missing_tag in missing_tags {
        if missing_tag.inc && !enable_root_fixer {
            continue;
        }

        let offset = (0..comment.lines.len())
            .find(|&idx| comment.line(idx).tag.is_some() || comment.line(idx).end)?;

        if missing_tag.remove {
            let idx = missing_tag.function_param_idx?;
            comment.insert(
                idx,
                offset + idx,
                true,
                tag_name,
                &missing_tag.name,
                missing_tag.r#type,
            )?;
            continue;
        }

        let remaining_roots =
            flattened_roots.get(missing_tag.function_param_idx.unwrap_or(0) + 1..).unwrap_or(&[]);
        let found_index = comment.tags.iter().position(|tag| {
            !tag.new_add
                && remaining_roots.iter().any(|root| {
                    tag.name == *root
                        || tag
                            .name
                            .strip_suffix(root.as_str())
                            .is_some_and(|rest| rest.ends_with('.'))
                })
        });
        let tag_line_count = comment
            .tags
            .iter()
            .take(found_index.unwrap_or(comment.tags.len()))
            .filter(|tag| found_index.is_some() || tag.tag == tag_name)
            .flat_map(|tag| &tag.lines)
            .filter(|&&line| !comment.all_lines[line].end)
            .count();

        let preferred = format!("@{tag_name}");
        let first_param_line = (0..comment.lines.len())
            .find(|&idx| comment.line(idx).tag.as_ref() == Some(&preferred));
        let base_offset = match first_param_line {
            Some(first_param_line) if found_index.is_none() => first_param_line,
            _ => offset,
        };

        comment.insert(
            tag_line_count,
            base_offset + tag_line_count,
            false,
            tag_name,
            &missing_tag.name,
            missing_tag.r#type,
        )?;
    }

    let fixed = comment
        .lines
        .iter()
        .map(|&line| comment.all_lines[line].text.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    (fixed != original).then_some(fixed)
}

fn parse_fix_comment(
    jsdoc: &JSDoc,
    comment_span: Span,
    tag_name: &str,
    source_text: &str,
) -> FixComment {
    let text = comment_span.source_text(source_text);
    let line_of = |offset: u32| {
        text[..(offset - comment_span.start) as usize].bytes().filter(|&b| b == b'\n').count()
    };

    let mut all_lines = vec![];
    let line_count = text.split('\n').count();
    if line_count == 1 {
        // Make a single line comment multiline, as `eslint-plugin-jsdoc` does when it adds tags
        let line_start =
            source_text[..comment_span.start as usize].rfind('\n').map_or(0, |idx| idx + 1);
        let indent_char = if source_text.as_bytes()[line_start] == b'\t' { "\t" } else { " " };
        let indent = indent_char.repeat(comment_span.start as usize - line_start);
        let content = text.trim_start_matches("/**").trim_end_matches("*/");
        let post_delimiter = &content[..content.len() - content.trim_start().len()];
        let content = content.trim();
        all_lines.push(FixLine {
            text: "/**".to_string(),
            start: String::new(),
            tag: None,
            end: false,
        });
        all_lines.push(FixLine {
            text: format!("{indent} *{post_delimiter}{content}"),
            start: format!("{indent} "),
            tag: content
                .starts_with('@')
                .then(|| content.split_whitespace().next().unwrap_or_default().to_string()),
            end: false,
        });
        all_lines.push(FixLine {
            text: format!("{indent} */"),
            start: format!("{indent} "),
            tag: None,
            end: true,
        });
    } else {
        for (idx, line) in text.split('\n').enumerate() {
            let (start, rest) = if idx == 0 {
                ("", line.trim_start_matches("/**"))
            } else {
                let rest = line.trim_start_matches([' ', '\t']);
                let start = &line[..line.len() - rest.len()];
                let rest = if rest.starts_with("*/") {
                    rest
                } else {
                    rest.strip_prefix('*').unwrap_or(rest)
                };
                (start, rest)
            };
            let end = idx == line_count - 1;
            let content = rest.trim_end().trim_end_matches("*/").trim();
            let tag = content
                .starts_with('@')
                .then(|| content.split_whitespace().next().unwrap_or_default().to_string());
            all_lines.push(FixLine { text: line.to_string(), start: start.to_string(), tag, end });
        }
    }

    let lines = (0..all_lines.len()).collect::<Vec<_>>();
    let tag_lines = jsdoc
        .tags()
        .iter()
        .map(|tag| if line_count == 1 { 0 } else { line_of(tag.kind.span.start) })
        .collect::<Vec<_>>();
    let tags = jsdoc
        .tags()
        .iter()
        .enumerate()
        .map(|(idx, tag)| {
            let first = tag_lines[idx];
            let last = if line_count == 1 {
                1
            } else {
                tag_lines.get(idx + 1).copied().unwrap_or(all_lines.len())
            };
            let name = if tag.kind.parsed() == tag_name {
                tag.type_name_comment().1.map_or("", |part| part.parsed())
            } else {
                ""
            };
            FixTag {
                tag: tag.kind.parsed().to_string(),
                name: name.to_string(),
                new_add: false,
                lines: (first..last.max(first + 1)).collect(),
            }
        })
        .collect();

    FixComment { all_lines, lines, tags }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        ("
			          /**
			           * @param foo
			           */
			          function quux (foo) {

			          }
			      ", None, None),
        (
            "
                      /**
                       * @param md
                       */
                      const component = (md) => {
                        md.renderer.rules.fence = (...args) => {
                          const [tokens, index] = args;
                          return tokens[index];
                        };
                      };
                  ",
            None,
            None,
        ),
        (
            "
                      /**
                       * Random float in [min, max).
                       * @param {number} min - Minimum float value.
                       * @param {number} max - Maximum float value.
                       * @returns {number} Random float in [min, max).
                       */
                      function randomRange(min, max) {
                        return min + Math.random() * (max - min);
                      }
                  ",
            None,
            None,
        ),

("
			          /**
			           * @param root0
			           * @param root0.foo
			           */
			          function quux ({foo}) {

			          }
			      ", None, None),
("
			          /**
			           * @param root0
			           * @param root0.foo
			           * @param root1
			           * @param root1.bar
			           */
			          function quux ({foo}, {bar}) {

			          }
			      ", None, None),
("
			          /**
			           * @inheritdoc
			           */
			          function quux (foo) {

			          }
			      ", None, None),
("
			          /**
			           * @arg foo
			           */
			          function quux (foo) {

			          }
			      ", None, Some(serde_json::json!({ "settings": { "jsdoc": { "tagNamePreference": { "param": "arg" } } } }))),
("
			          /**
			           * @override
			           * @param foo
			           */
			          function quux (foo) {

			          }
			      ", None, None),
("
			          /**
			           * @override
			           */
			          function quux (foo) {

			          }
			      ", None, None),
("
			          /**
			           * @override
			           */
			          function quux (foo) {

			          }
			      ", None, Some(serde_json::json!({ "settings": { "jsdoc": { "overrideReplacesDocs": true } } }))),
("
			          /**
			           * @ignore
			           */
			          function quux (foo) {

			          }
			      ", None, Some(serde_json::json!({ "settings": { "jsdoc": { "ignoreReplacesDocs": true } } }))),
("
			          /**
			           * @implements
			           */
			          function quux (foo) {

			          }
			      ", None, Some(serde_json::json!({ "settings": { "jsdoc": { "implementsReplacesDocs": true } } }))),
("
			          /**
			           * @inheritDoc
			           */
			          function quux (foo) {

			          }
			      ", None, None),
("
			          /**
			           * @override
			           */
			          class A {
			            /**
			              *
			              */
			            quux (foo) {

			            }
			          }
			      ", None, None),
("
			          /**
			           * @implements
			           */
			          class A {
			            /**
			             *
			             */
			            quux (foo) {

			            }
			          }
			      ", None, None),
("
			          /**
			           * @implements
			           */
			          function quux (foo) {

			          }
			      ", None, None),
("
			          /**
			           * @override
			           */
			          var A = class {
			            /**
			              *
			              */
			            quux (foo) {

			            }
			          }
			      ", None, None),
("
			          /**
			           * @override
			           */
			          export class A {
			            /**
			              *
			              */
			            quux (foo) {

			            }
			          }
			      ", None, None),
("
			          /**
			           * @implements
			           * @param foo
			           */
			          function quux (foo) {

			          }
			      ", None, None),
("
			          /**
			           * @augments
			           */
			          function quux (foo) {

			          }
			      ", None, Some(serde_json::json!({ "settings": { "jsdoc": { "augmentsExtendsReplacesDocs": true } } }))),
("
			          /**
			           * @augments
			           * @param foo
			           */
			          function quux (foo) {

			          }
			      ", None, None),
("
			          /**
			           * @extends
			           */
			          function quux (foo) {

			          }
			      ", None, Some(serde_json::json!({ "settings": { "jsdoc": { "augmentsExtendsReplacesDocs": true } } }))),
("
			          /**
			           * @override
			           */
			          class A {
			            /**
			             *
			             */
			            quux (foo) {

			            }
			          }
			      ", None, Some(serde_json::json!({ "settings": { "jsdoc": { "overrideReplacesDocs": true } } }))),
("
			          /**
			           * @ignore
			           */
			          class A {
			            /**
			             *
			             */
			            quux (foo) {

			            }
			          }
			      ", None, Some(serde_json::json!({ "settings": { "jsdoc": { "ignoreReplacesDocs": true } } }))),
("
			          /**
			           * @implements
			           */
			          class A {
			            /**
			             *
			             */
			            quux (foo) {

			            }
			          }
			      ", None, Some(serde_json::json!({ "settings": { "jsdoc": { "implementsReplacesDocs": true } } }))),
("
			          /**
			           * @augments
			           */
			          class A {
			            /**
			             *
			             */
			            quux (foo) {

			            }
			          }
			      ", None, Some(serde_json::json!({ "settings": { "jsdoc": { "augmentsExtendsReplacesDocs": true } } }))),
("
			          /**
			           * @extends
			           */
			          class A {
			            /**
			             *
			             */
			            quux (foo) {

			            }
			          }
			      ", None, Some(serde_json::json!({ "settings": { "jsdoc": { "augmentsExtendsReplacesDocs": true } } }))),
("
			          /**
			           * @extends
			           * @param foo
			           */
			          function quux (foo) {

			          }
			      ", None, None),
("
			          /**
			           * @internal
			           */
			          function quux (foo) {

			          }
			      ", None, Some(serde_json::json!({ "settings": { "jsdoc": { "ignoreInternal": true } } }))),
("
			          /**
			           * @private
			           */
			          function quux (foo) {

			          }
			      ", None, Some(serde_json::json!({ "settings": { "jsdoc": { "ignorePrivate": true } } }))),
("
			          /**
			           * @access private
			           */
			          function quux (foo) {

			          }
			      ", None, Some(serde_json::json!({ "settings": { "jsdoc": { "ignorePrivate": true } } }))),
("
			          // issue 182: optional chaining
			          /** @const {boolean} test */
			          const test = something?.find(_ => _)
			      ", None, None), // {        "parser": babelEslintParser,      },
("
			          /**
			           * @type {MyCallback}
			           */
			          function quux () {

			          }
			      ", Some(serde_json::json!([{ "exemptedBy": ["type"] }])), None),
("
			        export class SomeClass {
			          /**
			           * @param property
			           */
			          constructor(private property: string) {}
			        }
			      ", None, None), // {        "parser": typescriptEslintParser,        "sourceType": "module",      },
("
			      /**
			       * Assign the project to an employee.
			       *
			       * @param {object} employee - The employee who is responsible for the project.
			       * @param {string} employee.name - The name of the employee.
			       * @param {string} employee.department - The employee's department.
			       */
			      function assign({name, department}) {
			        // ...
			      }
			      ", None, None),
("
			    export abstract class StephanPlugin<O, D> {

			        /**
			         * Called right after Stephan loads the plugin file.
			         *
			         * @example
			         *```typescript
			         * type Options = {
			         *      verbose?: boolean;
			         *      token?: string;
			         * }
			         * ```
			         *
			         * Note that your Options type should only have optional properties...
			         *
			         * @param args Arguments compiled and provided by StephanClient.
			         * @param args.options The options as provided by the user, or an empty object if not provided.
			         * @param args.client The options as provided by the user, or an empty object if not provided.
			         * @param defaultOptions The default options as provided by the plugin, or an empty object.
			         */
			        public constructor({options, client}: {
			            options: O;
			            client: unknown;
			        }, defaultOptions: D) {

			        }
			    }
			      ", None, None), // {        "parser": typescriptEslintParser      },
("
			        export abstract class StephanPlugin<O, D> {

			        /**
			         * Called right after Stephan loads the plugin file.
			         *
			         * @example
			         *```typescript
			         * type Options = {
			         *      verbose?: boolean;
			         *      token?: string;
			         * }
			         * ```
			         *
			         * Note that your Options type should only have optional properties...
			         *
			         * @param args Arguments compiled and provided by StephanClient.
			         * @param args.options The options as provided by the user, or an empty object if not provided.
			         * @param args.client The options as provided by the user, or an empty object if not provided.
			         * @param args.client.name The name of the client.
			         * @param defaultOptions The default options as provided by the plugin, or an empty object.
			         */
			        public constructor({ options, client: { name } }: {
			            options: O;
			            client: { name: string };
			        }, defaultOptions: D) {

			        }
			    }
			      ", None, None), // {        "parser": typescriptEslintParser      },
("
			      /**
			      * @param {string} cb
			      */
			      function createGetter (cb) {
			        return function (...args) {
			          cb();
			        };
			      }
			      ", None, None),
("
			      /**
			       * @param cfg
			       * @param cfg.num
			       */
			      function quux ({num, ...extra}) {
			      }
			      ", None, None),
("
			      /**
			      * Converts an SVGRect into an object.
			      * @param {SVGRect} bbox - a SVGRect
			      */
			      const bboxToObj = function ({x, y, width, height}) {
			        return {x, y, width, height};
			      };
			      ", None, None),
("
			      /**
			      * Converts an SVGRect into an object.
			      * @param {object} bbox - a SVGRect
			      */
			      const bboxToObj = function ({x, y, width, height}) {
			        return {x, y, width, height};
			      };
			      ", Some(serde_json::json!([{ "checkTypesPattern": "SVGRect" }])), None),
("
			      class CSS {
			        /**
			         * Set one or more CSS properties for the set of matched elements.
			         *
			         * @param {Object} propertyObject - An object of property-value pairs to set.
			         */
			        setCssObject(propertyObject: {[key: string]: string | number}): void {
			        }
			      }
			      ", None, None), // {        "parser": typescriptEslintParser      },
("
			          /**
			           * @param foo
			           * @param bar
			           * @param cfg
			           */
			          function quux (foo, bar, {baz}) {

			          }
			      ", Some(serde_json::json!([{ "checkDestructured": false }])), None),
("
			          /**
			           * @param foo
			           * @param bar
			           */
			          function quux (foo, bar, {baz}) {

			          }
			      ", Some(serde_json::json!([{ "checkDestructuredRoots": false }])), None),
(r#"
			          /**
			           * @param root
			           * @param root.foo
			           */
			          function quux ({"foo": bar}) {

			          }
			      "#, None, None),
(r#"
			          /**
			           * @param root
			           * @param root."foo"
			           */
			          function quux ({foo: bar}) {

			          }
			      "#, None, None),
("
			      /**
			       * Description.
			       * @param {string} b Description `/**`.
			       */
			      module.exports = function a(b) {
			        console.info(b);
			      };
			      ", None, None),
("
			      /**
			       * Description.
			       * @param {Object} options Options.
			       * @param {FooBar} options.foo foo description.
			       */
			      function quux ({ foo: { bar } }) {}
			      ", None, None),
("
			      /**
			       * Description.
			       * @param {FooBar} options
			       * @param {Object} options.foo
			       */
			      function quux ({ foo: { bar } }) {}
			      ", Some(serde_json::json!([{ "checkTypesPattern": "FooBar" }])), None),
(r#"
			      /**
			       * @param obj
			       * @param obj.data
			       * @param obj.data."0"
			       * @param obj.data."1"
			       * @param obj.data."2"
			       * @param obj.defaulting
			       * @param obj.defaulting."0"
			       * @param obj.defaulting."1"
			       */
			      function Item({
			        data: [foo, bar, ...baz],
			        defaulting: [quux, xyz] = []
			      }) {
			      }
			      "#, None, None),
("
			      /**
			      * Returns a number.
			      * @param {Object} props Props.
			      * @param {Object} props.prop Prop.
			      * @return {number} A number.
			      */
			      export function testFn1 ({ prop = { a: 1, b: 2 } }) {
			      }
			      ", Some(serde_json::json!([{ "useDefaultObjectProperties": false }])), None), // {        "sourceType": "module",      },
("
			      /**
			       * @param this The this object
			       * @param bar number to return
			       * @returns number returned back to caller
			       */
			      function foo(this: T, bar: number): number {
			        console.log(this.name);
			        return bar;
			      }
			      ", None, None), // {        "parser": typescriptEslintParser      },
("
			      /**
			       * @param bar number to return
			       * @returns number returned back to caller
			       */
			      function foo(this: T, bar: number): number {
			        console.log(this.name);
			        return bar;
			      }
			      ", None, None), // {        "parser": typescriptEslintParser      },
("
			        /**
			         * Returns the sum of two numbers
			         * @param options Object to destructure
			         * @param options.a First value
			         * @param options.b Second value
			         * @returns Sum of a and b
			         */
			        function sumDestructure(this: unknown, { a, b }: { a: number, b: number }) {
			          return a + b;
			        }
			      ", None, None), // {        "parser": typescriptEslintParser,      }
        // https://github.com/oxc-project/oxc/issues/10253
        ("
            /** @typedef {import('../types.d.ts').FileURL} FileURL */

            /**
             * @type {import('node:module').ResolveHook}
             */
            async function resolveJSONC(specifier, ctx, nextResolve) {}
        ", None, None),
        (
            r#"
			      /**
			       * A shiki transformer.
			       */
			      const shikiTransformer: ShikiTransformer = {
			        name: "example",
			        tokens(tokens) {
			        }
			      };
			      "#,
            None,
            None,
        ),
        (
            "
				          /**
				           * Some desc.
				           */
				          function quux (a, b) {}
				      ",
            Some(
                serde_json::json!([{ "ignoreWhenAllParamsMissing": true }]),
            ),
            None,
        ),
        (
            "
				          /**
				           *
				           */
				          const quux: FunctionInterface = function quux (foo) {
				          };
				      ",
            Some(
                serde_json::json!([{ "interfaceExemptsParamsCheck": true }]),
            ),
            None,
        ),
        (
            "
				          /**
				           *
				           */
				          function quux ({
				            abc,
				            def
				          }: FunctionInterface) {
				          }
				      ",
            Some(
                serde_json::json!([{ "interfaceExemptsParamsCheck": true }]),
            ),
            None,
        ),
        (
            "
				          /**
				           *
				           */
				          export async function fetchMarketstackEOD(
				            parameters: FetchEODParameters,
				          ): Promise<MarketstackDataPoint[]>
				          {
				            // ...
				          };
				      ",
            Some(
                serde_json::json!([{ "interfaceExemptsParamsCheck": true }]),
            ),
            None,
        ),
        (
            "
            /** @param base - Base value. */
            function outer(base: number): number {
                function inner(value: number): number {
                    return value + base;
                }
                return inner(base);
            }
            /** @param base - Base value. */
            export function exportedOuter(base: number): number {
                function inner(value: number): number {
                    return value + base;
                }
                return inner(base);
            }
            export const use = outer;
            ",
            None,
            None,
        ),
        (
            "
            /** @param type the type */
            function register(type: string): void {
                const listeners: Record<string, unknown> = {};
                listeners[type] = function callback(e: Event): void {
                    void e;
                };
            }
            export { register };
            ",
            None,
            Some(serde_json::json!({ "settings": { "jsdoc": { "mode": "typescript" } } })),
        ),
        (
            "
            /** @param type the type */
            function register(type: string): void {
                const listeners: Record<string, unknown> = {};
                listeners[type] = (e: Event): void => {
                    void e;
                };
            }
            export { register };
            ",
            None,
            Some(serde_json::json!({ "settings": { "jsdoc": { "mode": "typescript" } } })),
        ),
        // https://github.com/oxc-project/oxc/issues/28859
        (
            r#"
            /**
             * For example, if the map looks like this `{ "domain1.com": "test.local" }
             *
             * @param p the param
             */
            export function f(p: string): void {
                void p;
            }
            "#,
            None,
            Some(serde_json::json!({ "settings": { "jsdoc": { "mode": "typescript" } } })),
        ),
        // Cases added from eslint-plugin-jsdoc v65.0.1 `test/rules/assertions/requireParam.js`.
        (
            r"
          /**
           * @override
           */
          class A {
            /**
            * @param foo
            */
            quux (foo) {

            }
          }
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @implements
         */
        class A {
          /**
           * @param foo
           */
          quux (foo) {

          }
        }
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @augments
         */
        class A {
          /**
           * @param foo
           */
          quux (foo) {

          }
        }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           * @extends
           */
          class A {
            /**
             * @param foo
             */
            quux (foo) {

            }
          }
      ",
            None,
            None,
        ),
        (
            r"
          /** @type {RequestHandler} */
          function foo(req, res, next) {}
      ",
            None,
            None,
        ),
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        // /**
        //  *
        //  */
        // function quux (foo) {
        //
        // }
        //       ",
        //     Some(serde_json::json!([{"contexts":["ArrowFunctionExpression"]}])),
        //     None,
        // ),
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        //       /**
        //       * A function with return type
        //       *
        //       * @param id
        //       */
        //       let test = (): (id: number) => string =>
        //       {
        // return (id) => `${id}`;
        //       }
        //       ",
        //     Some(serde_json::json!([{"contexts":["TSFunctionType"]}])),
        //     None,
        // ),
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        //       /**
        //        * [A description]
        //        */
        //       class A {
        // /**
        //  * @param config
        //  */
        // constructor (config: SomeConfig) {
        //   super(config);
        // }
        //       }
        //       ",
        //     Some(serde_json::json!([{"contexts":["MethodDefinition"]}])),
        //     None,
        // ),
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        //       /**
        //        * Test
        //        */
        //       ",
        //     Some(serde_json::json!([{"contexts":["any"]}])),
        //     None,
        // ),
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        //       /**
        //        * Helper function to warp to a custom stage/level.
        //        */
        //        export function setCustomStage(): void {}
        //        ",
        //     Some(serde_json::json!([{"contexts":["any"]}])),
        //     None,
        // ),
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        // /** {@link someOtherval} */
        // function a (b) {}
        //       ",
        //     Some(serde_json::json!([{"contexts":[{"comment":"*:not(JsdocBlock:has(JsdocInlineTag[tag=link]))","context":"FunctionDeclaration"}]}])),
        //     None,
        // ),
        // Disabled: the `contexts` setting is not supported.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        // /**
        //  *
        //  */
        // const inner = (c: number, d: string): void => {
        //   console.log(c);
        //   console.log(d);
        // };
        //       ",
        //     None,
        //     Some(serde_json::json!({"settings":{"jsdoc":{"contexts":["VariableDeclaration"]}}})),
        // ),
        (
            r"
        /**
         * Test function with param.
         * @param foo - Test param.
         */
        function myFunction(foo: string): void;
        /**
         * Test function without param.
         */
        function myFunction(): void;
        function myFunction(foo?: string) {}
      ",
            None,
            None,
        ),
        (
            "
			      class SomeClass {
			        /**
			         * Desc.
			         */
			        get foo() { return 1; }
			        /**
			         * Desc.
			         */
			        set foo(value) {}
			      }
			      ",
            None,
            None,
        ),
        (
            r"
          /**
           * @param arg0
           * @param arg0.foo
           * @param arg1
           * @param arg1.bar
           */
          function quux ({foo}, {bar}) {

          }
      ",
            Some(serde_json::json!([{"unnamedRootBase":["arg"]}])),
            None,
        ),
        (
            r"
          /**
           * @param arg
           * @param arg.foo
           * @param config0
           * @param config0.bar
           * @param config1
           * @param config1.baz
           */
          function quux ({foo}, {bar}, {baz}) {

          }
      ",
            Some(serde_json::json!([{"unnamedRootBase":["arg","config"]}])),
            None,
        ),
        (
            r#"
      /**
        * @param {GenericArray} cfg
        * @param {number} cfg."0"
       */
      function baar ([a, ...extra]) {
        //
      }
      "#,
            Some(serde_json::json!([{"enableRestElementFixer":false}])),
            None,
        ),
        (
            r"
      /**
        * @param a
       */
      function baar (a, ...extra) {
        //
      }
      ",
            Some(serde_json::json!([{"enableRestElementFixer":false}])),
            None,
        ),
        (
            r"
        /**
         * @param {string}
         *   foo The foo.
         */
        export function x(foo) {
          console.log(foo);
        }
      ",
            None,
            None,
        ),
        (
            r"
        /** @abstract */
        class base {
        /** @param {boolean} arg0 */
        constructor(arg0) {}
        }

        class foo extends base {
        /** @inheritDoc */
        constructor(arg0) {
        super(arg0);
        this.arg0 = arg0;
        }
        }
      ",
            None,
            Some(serde_json::json!({"settings":{"jsdoc":{"mode":"closure"}}})),
        ),
    ];

    let fail = vec![
        (
            "
			          /**
			           *
			           */
			          function quux (foo) {

			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux ({foo}) {

			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @param foo
			           */
			          function quux (foo, bar, {baz}) {

			          }
			      ",
            Some(serde_json::json!([{ "checkDestructured": false }])),
            None,
        ),
        (
            "
			          /**
			           * @param foo
			           */
			          function quux (foo, bar, {baz}) {

			          }
			      ",
            Some(serde_json::json!([{ "checkDestructuredRoots": false }])),
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux ({foo: bar = 5} = {}) {

			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @param
			           */
			          function quux ({foo}) {

			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @param options
			           */
			          function quux ({foo}) {

			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @param
			           */
			          function quux ({ foo, bar: { baz }}) {

			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux (foo, bar) {

			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @param foo
			           */
			          function quux (foo, bar) {

			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @param bar
			           */
			          function quux (foo, bar, baz) {

			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @param foo
			           * @param bar
			           */
			          function quux (foo, bar, baz) {

			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @param baz
			           */
			          function quux (foo, bar, baz) {

			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @param
			           */
			          function quux (foo) {

			          }
			      ",
            None,
            Some(
                serde_json::json!({ "settings": { "jsdoc": { "tagNamePreference": { "param": "arg" } } } }),
            ),
        ),
        (
            "
			          /**
			           * @override
			           */
			          function quux (foo) {

			          }
			      ",
            None,
            Some(serde_json::json!({ "settings": { "jsdoc": { "overrideReplacesDocs": false } } })),
        ),
        (
            "
			          /**
			           * @ignore
			           */
			          function quux (foo) {

			          }
			      ",
            None,
            Some(serde_json::json!({ "settings": { "jsdoc": { "ignoreReplacesDocs": false } } })),
        ),
        (
            "
			          /**
			           * @implements
			           */
			          function quux (foo) {

			          }
			      ",
            None,
            Some(
                serde_json::json!({ "settings": { "jsdoc": { "implementsReplacesDocs": false } } }),
            ),
        ),
        (
            "
			          /**
			           * @augments
			           */
			          function quux (foo) {

			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @extends
			           */
			          function quux (foo) {

			          }
			      ",
            None,
            None,
        ),
        (
            "
			      /**
			       *
			       */
			      function quux ({bar, baz}, foo) {
			      }
			      ",
            None,
            None,
        ),
        (
            "
			      /**
			       *
			       */
			      function quux (foo, {bar, baz}) {
			      }
			      ",
            None,
            None,
        ),
        (
            "
			      /**
			       *
			       */
			      function quux ([bar, baz], foo) {
			      }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           *
			           */
			          function quux (foo) {
			          }
			      ",
            Some(serde_json::json!([{ "exemptedBy": ["notPresent"] }])),
            None,
        ),
        (
            "
			          /**
			           * @inheritdoc
			           */
			          function quux (foo) {

			          }
			      ",
            Some(serde_json::json!([{ "exemptedBy": [] }])),
            None,
        ),
        (
            "
			          /**
			           * Assign the project to a list of employees.
			           * @param {object[]} employees - The employees who are responsible for the project.
			           * @param {string} employees[].name - The name of an employee.
			           * @param {string} employees[].department - The employee's department.
			           */
			          function assign (employees, name) {

			          };
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @param baz
			           * @param options
			           */
			          function quux (baz, {foo: bar}) {

			          }
			      ",
            None,
            None,
        ),
        (
            "
			      class Client {
			        /**
			         * Set collection data.
			         * @return {Promise<Object, Error>}
			         */
			        async setData(
			          data: { last_modified?: number }
			        ) {}
			      }
			      ",
            None,
            None,
        ), // {        "parser": typescriptEslintParser      },
        (
            "
			      /**
			       * @param cfg
			       * @param cfg.num
			       */
			      function quux ({num, ...extra}) {
			      }
			      ",
            Some(serde_json::json!([{ "checkRestProperty": true }])),
            None,
        ),
        (
            "
			      /**
			       * @param cfg
			       * @param cfg.opts
			       * @param cfg.opts.num
			       */
			      function quux ({opts: {num, ...extra}}) {
			      }
			      ",
            Some(serde_json::json!([{ "checkRestProperty": true }])),
            None,
        ),
        (
            r#"
			      /**
			       * @param {GenericArray} cfg
			       * @param {number} cfg."0"
			       */
			      function baar ([a, ...extra]) {
			        //
			      }
			      "#,
            None,
            None,
        ),
        (
            "
			      /**
			       * @param a
			       */
			      function baar (a, ...extra) {
			        //
			      }
			      ",
            None,
            None,
        ),
        (
            "
			        export class SomeClass {
			          /**
			           * @param property
			           */
			          constructor(private property: string, private foo: number) {}
			        }
			      ",
            None,
            None,
        ),
        (
            "
			      /**
			       * Converts an SVGRect into an object.
			       * @param {SVGRect} bbox - a SVGRect
			       */
			      const bboxToObj = function ({x, y, width, height}) {
			        return {x, y, width, height};
			      };
			      ",
            Some(serde_json::json!([{ "checkTypesPattern": "SVGRect" }])),
            None,
        ),
        (
            "
			      /**
			       * Converts an SVGRect into an object.
			       * @param {object} bbox - a SVGRect
			       */
			      const bboxToObj = function ({x, y, width, height}) {
			        return {x, y, width, height};
			      };
			      ",
            None,
            None,
        ),
        (
            "
			      module.exports = class GraphQL {
			        /**
			         * @param fetchOptions
			         * @param cacheKey
			         */
			        fetch = ({ url, ...options }, cacheKey) => {
			        }
			      };
			      ",
            Some(serde_json::json!([{ "checkRestProperty": true }])),
            None,
        ), // {        "parser": babelEslintParser,      },
        (
            "
			(function() {
				/**
				 * A function.
				 */
				function f(param) {
					return !param;
				}
			})();
			      ",
            None,
            None,
        ),
        (
            "
			      /**
			       * Description.
			       * @param {Object} options
			       * @param {Object} options.foo
			       */
			      function quux ({ foo: { bar } }) {}
			      ",
            None,
            None,
        ),
        (
            "
			      /**
			       * Description.
			       * @param {FooBar} options
			       * @param {FooBar} options.foo
			       */
			      function quux ({ foo: { bar } }) {}
			      ",
            Some(serde_json::json!([{ "checkTypesPattern": "FooBar" }])),
            None,
        ),
        (
            "
			      /**
			       * Description.
			       * @param {Object} options
			       * @param {FooBar} foo
			       */
			      function quux ({ foo: { bar } }) {}
			      ",
            None,
            None,
        ),
        (
            "
			      /**
			       * Description.
			       * @param {Object} options
			       * @param options.foo
			       */
			      function quux ({ foo: { bar } }) {}
			      ",
            None,
            None,
        ),
        (
            "
			      /**
			       * Description.
			       * @param {object} options Options.
			       * @param {object} options.foo A description.
			       * @param {object} options.foo.bar
			       */
			      function foo({ foo: { bar: { baz } }}) {}
			      ",
            None,
            None,
        ),
        (
            "
			      /**
			      * Returns a number.
			      * @param {Object} props Props.
			      * @param {Object} props.prop Prop.
			      * @return {number} A number.
			      */
			      export function testFn1 ({ prop = { a: 1, b: 2 } }) {
			      }
			      ",
            Some(serde_json::json!([{ "useDefaultObjectProperties": true }])),
            None,
        ), // {        "sourceType": "module",      },
        (
            "
			        /** Foo. */
			        function foo(a, b, c) {}
			      ",
            None,
            None,
        ),
        // https://github.com/oxc-project/oxc/issues/19139#issuecomment-3875380106
        (
            r#"
			const shikiTransformer: ShikiTransformer = {
				name: "example",
				/**
				 * A shiki transformer.
				 */
			        tokens(tokens) {
			        }
			      };
			      "#,
            None,
            None,
        ),
        (
            "
				          /**
				           * Some desc.
				           * @param a
				           */
				          function quux (a, b) {}
				      ",
            Some(serde_json::json!([{ "ignoreWhenAllParamsMissing": true }])),
            None,
        ),
        (
            "
				          /**
				           *
				           */
				          const quux = function quux (foo) {
				          };
				      ",
            Some(serde_json::json!([{ "interfaceExemptsParamsCheck": true }])),
            None,
        ),
        (
            "
				          /**
				           *
				           */
				          function quux ({
				            abc,
				            def
				          }) {
				          }
				      ",
            Some(serde_json::json!([{ "interfaceExemptsParamsCheck": true }])),
            None,
        ),
        // https://github.com/oxc-project/oxc/issues/28859
        (
            "
            /**
             * Example { a
             *
             * @param p the param
             */
            export function f(p: string, q: string): void {
                void p;
                void q;
            }
            ",
            None,
            Some(serde_json::json!({ "settings": { "jsdoc": { "mode": "typescript" } } })),
        ),
        // Cases added from eslint-plugin-jsdoc v65.0.1 `test/rules/assertions/requireParam.js`.
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        //    /**
        //     *
        //     */
        //    function quux (foo) {
        //
        //    }
        //        ",
        //     Some(serde_json::json!([{"contexts":["FunctionDeclaration"]}])),
        //     None,
        // ),
        (
            r"
          /**
           * @param root0
           * @param root0.foo
           * @param root0.bar.baz
           */
          function quux ({ foo, bar: { baz }}) {
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           * @override
           */
          class A {
            /**
             *
             */
            quux (foo) {

            }
          }
      ",
            None,
            Some(serde_json::json!({"settings":{"jsdoc":{"overrideReplacesDocs":false}}})),
        ),
        (
            r"
          /**
           * @ignore
           */
          class A {
            /**
             *
             */
            quux (foo) {

            }
          }
      ",
            None,
            Some(serde_json::json!({"settings":{"jsdoc":{"ignoreReplacesDocs":false}}})),
        ),
        (
            r"
          /**
           * @implements
           */
          class A {
            /**
             *
             */
            quux (foo) {

            }
          }
      ",
            None,
            Some(serde_json::json!({"settings":{"jsdoc":{"implementsReplacesDocs":false}}})),
        ),
        (
            r"
          /**
           * @augments
           */
          class A {
            /**
             *
             */
            quux (foo) {

            }
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           * @extends
           */
          class A {
            /**
             *
             */
            quux (foo) {

            }
          }
      ",
            None,
            None,
        ),
        // Disabled: blocked tags (`tagNamePreference` set to `false`) are reported by `check-tag-names` only.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        //   /**
        //    * @param
        //    */
        //   function quux (foo) {
        //
        //   }
        //       ",
        //     None,
        //     Some(serde_json::json!({"settings":{"jsdoc":{"tagNamePreference":{"param":false}}}})),
        // ),
        // Disabled: the `mode` setting is not supported, Oxc handles both JS and TS.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        //   /**
        //    * @inheritdoc
        //    */
        //   function quux (foo) {
        //
        //   }
        //       ",
        //     None,
        //     Some(serde_json::json!({"settings":{"jsdoc":{"mode":"closure"}}})),
        // ),
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        //       interface ITest {
        //       /**
        //        * Test description.
        //        */
        //       TestMethod(id: number): void;
        //       }
        //       ",
        //     Some(serde_json::json!([{"contexts":["TSMethodSignature"]}])),
        //     None,
        // ),
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        //       /**
        //        * A test class.
        //        */
        //       abstract class TestClass
        //       {
        //       /**
        //        * A test method.
        //        */
        //       abstract TestFunction(id);
        //       }
        //       ",
        //     Some(serde_json::json!([{"contexts":["TSEmptyBodyFunctionExpression"]}])),
        //     None,
        // ),
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        //       /**
        //        * A test class.
        //        */
        //       declare class TestClass
        //       {
        //       /**
        //        *
        //        */
        //       TestMethod(id);
        //       }
        //       ",
        //     Some(serde_json::json!([{"contexts":["TSEmptyBodyFunctionExpression"]}])),
        //     None,
        // ),
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        //       /**
        //        * A test function.
        //        */
        //       declare let TestFunction: (id) => void;
        //       ",
        //     Some(serde_json::json!([{"contexts":["TSFunctionType"]}])),
        //     None,
        // ),
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        // /**
        //  * A test function.
        //  */
        // let TestFunction: (id) => void;
        //       ",
        //     Some(serde_json::json!([{"contexts":["TSFunctionType"]}])),
        //     None,
        // ),
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        // /**
        //  * A test function.
        //  */
        // function test(
        //   processor: (id: number) => string
        // ) {
        //   return processor(10);
        // }
        //       ",
        //     Some(serde_json::json!([{"contexts":["TSFunctionType"]}])),
        //     None,
        // ),
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        // /**
        //  * A test function.
        //  */
        // let test = (processor: (id: number) => string) =>
        // {
        //   return processor(10);
        // }
        //       ",
        //     Some(serde_json::json!([{"contexts":["TSFunctionType"]}])),
        //     None,
        // ),
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        // class TestClass {
        //   /**
        //   * A class property.
        //   */
        //   public Test: (id: number) => string;
        // }
        //       ",
        //     Some(serde_json::json!([{"contexts":["TSFunctionType"]}])),
        //     None,
        // ),
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        // class TestClass {
        //   /**
        //    * A class method.
        //    */
        //   public TestMethod(): (id: number) => string
        //   {
        //   }
        // }
        //       ",
        //     Some(serde_json::json!([{"contexts":["TSFunctionType"]}])),
        //     None,
        // ),
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        // interface TestInterface {
        // /**
        //  * An interface property.
        //  */
        // Test: (id: number) => string;
        // }
        //       ",
        //     Some(serde_json::json!([{"contexts":["TSFunctionType"]}])),
        //     None,
        // ),
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        // interface TestInterface {
        //   /**
        //    * An interface method.
        //    */
        //   TestMethod(): (id: number) => string;
        // }
        //       ",
        //     Some(serde_json::json!([{"contexts":["TSFunctionType"]}])),
        //     None,
        // ),
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        // /**
        //  * A function with return type
        //  */
        // function test(): (id: number) => string;
        //       ",
        //     Some(serde_json::json!([{"contexts":["TSFunctionType"]}])),
        //     None,
        // ),
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        // /**
        //  * A function with return type
        //  */
        // let test = (): (id: number) => string =>
        // {
        //   return (id) => `${id}`;
        // }
        //       ",
        //     Some(serde_json::json!([{"contexts":["TSFunctionType"]}])),
        //     None,
        // ),
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        // /**
        //  * @param foo Some number.
        //  * @param bar Some number.
        //  */
        // export function myPublicFunction(foo: number, bar: number, baz: number) {}
        //       ",
        //     Some(serde_json::json!([{"contexts":[{"comment":"JsdocBlock:has(JsdocTag[tag=\"param\"])","context":"FunctionDeclaration"}]}])),
        //     None,
        // ),
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        //       /**
        //        * Helper function to warp to a custom stage/level.
        //        *
        //        * @param name The name
        //        * @param firstFloor Optional.
        //        */
        //        export function setCustomStage(
        //  name: string,
        //  firstFloor = true,
        //  verbose = false,
        //        ): void {}
        //       ",
        //     Some(serde_json::json!([{"contexts":["any"]}])),
        //     None,
        // ),
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        //       /**
        //        * [A description]
        //        */
        //       class A {
        // /**
        //  * openConfirmModal
        //  * @memberof CreateEditTestWizardComponent
        //  */
        // public openConfirmModal(btnState: string) {
        //   this.modalBtnState = btnState;
        //   this.openModal();
        // }
        //       }
        //       ",
        //     Some(serde_json::json!([{"contexts":["MethodDefinition"]}])),
        //     None,
        // ),
        (
            r"
        class A {
          /**
           * @param root0
           * @param root0.foo
           */
          quux({ foo }, { bar }) {
            console.log(foo, bar);
          }
        }
      ",
            None,
            None,
        ),
        // Disabled: `contexts` is not implemented by this rule, and `deny_unknown_fields` rejects it.
        // See https://github.com/oxc-project/oxc/issues/1170#issuecomment-1963274445
        // (
        //     r"
        // /**
        //  * Some test function type.
        //  */
        // export type Test = (foo: number) => string;
        //       ",
        //     Some(serde_json::json!([{"contexts":["TSFunctionType"]}])),
        //     None,
        // ),
        (
            r"
          /**
           * @param foo
           * @param baz
           * @returns {number}
           */
          function quux (foo, bar, baz) {
            return foo + bar + baz;
          }
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @example
         * ```ts
         * app.use(checkResourceOwnership({ entryPoint: 'seller_product' }));
         * ```
         *
         * @example
         * ```ts
         * app.use(checkResourceOwnership({ entryPoint: 'service_zone' }));
         * ```
         *
         * @param options - configuration
         * @param options.entryPoint
         * @param options.filterField
         * @param options.paramIdField
         */
        export const checkResourceOwnership = ({ entryPoint, filterField, paramIdField, resourceId = () => '' }) => {};
      ",
            None,
            None,
        ),
        (
            "
      class Client {
        /**
         * Set collection data.
         * @param  {Object}   data                    The collection data object.
         * @param  {number}   data.last_modified
         * @param  {Object}   options            The options object.
         * @param  {Object}   [options.headers]       The headers object option.
         * @param  {Number}   [options.retry=0]       Number of retries to make
         *     when faced with transient errors.
         * @param  {Boolean}  [options.safe]          The safe option.
         * @param  {Boolean}  [options.patch]         The patch option.
         * @param  {Number}   [options.last_modified] The last_modified option.
         * @return {Promise<Object, Error>}
         */
        async setData(
          data: { last_modified?: number },
          options: {
            headers?: Record<string, string>;
            safe?: boolean;
            retry?: number;
            patch?: boolean;
            last_modified?: number;
            permissions?: [];
          } = {}
        ) {}
      }
      ",
            None,
            None,
        ),
        (
            "
			      class SomeClass {
			        /**
			         * Desc.
			         */
			        set foo(value) {}
			      }
			      ",
            Some(serde_json::json!([{ "checkSetters": true }])),
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux ({foo}) {

          }
      ",
            Some(serde_json::json!([{"enableFixer":false}])),
            None,
        ),
        (
            r"
          /**
           * @param
           */
          function quux ({foo}) {

          }
      ",
            Some(serde_json::json!([{"autoIncrementBase":1}])),
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux ({foo}, {bar}) {

          }
      ",
            Some(serde_json::json!([{"unnamedRootBase":["arg"]}])),
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux ({foo}, {bar}) {

          }
      ",
            Some(serde_json::json!([{"unnamedRootBase":["arg","config"]}])),
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux ({foo}, {bar}) {

          }
      ",
            Some(serde_json::json!([{"enableRootFixer":false,"unnamedRootBase":["arg","config"]}])),
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux (foo) {

          }
      ",
            Some(serde_json::json!([{"enableFixer":false}])),
            None,
        ),
    ];

    // eslint-plugin-jsdoc v65.0.1 invalid cases with their `output`, or unchanged code when there is none.
    let fix = vec![
        (
            r"
          /**
           *
           */
          function quux (foo) {

          }
      ",
            r"
          /**
           *
           * @param foo
           */
          function quux (foo) {

          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux ({foo}) {

          }
      ",
            r"
          /**
           *
           * @param root0
           * @param root0.foo
           */
          function quux ({foo}) {

          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           * @param foo
           */
          function quux (foo, bar, {baz}) {

          }
      ",
            r"
          /**
           * @param foo
           * @param bar
           * @param root0
           */
          function quux (foo, bar, {baz}) {

          }
      ",
            Some(serde_json::json!([{"checkDestructured":false}])),
            None,
        ),
        (
            r"
          /**
           * @param foo
           */
          function quux (foo, bar, {baz}) {

          }
      ",
            r"
          /**
           * @param foo
           * @param bar
           */
          function quux (foo, bar, {baz}) {

          }
      ",
            Some(serde_json::json!([{"checkDestructuredRoots":false}])),
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux ({foo}) {

          }
      ",
            r"
          /**
           *
           */
          function quux ({foo}) {

          }
      ",
            Some(serde_json::json!([{"enableFixer":false}])),
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux ({foo: bar = 5} = {}) {

          }
      ",
            r"
          /**
           *
           * @param root0
           * @param root0.foo
           */
          function quux ({foo: bar = 5} = {}) {

          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           * @param
           */
          function quux ({foo}) {

          }
      ",
            r"
          /**
           * @param root0
           * @param root0.foo
           */
          function quux ({foo}) {

          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           * @param
           */
          function quux ({foo}) {

          }
      ",
            r"
          /**
           * @param root1
           * @param root1.foo
           */
          function quux ({foo}) {

          }
      ",
            Some(serde_json::json!([{"autoIncrementBase":1}])),
            None,
        ),
        (
            r"
          /**
           * @param options
           */
          function quux ({foo}) {

          }
      ",
            r"
          /**
           * @param options
           * @param options.foo
           */
          function quux ({foo}) {

          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           * @param
           */
          function quux ({ foo, bar: { baz }}) {

          }
      ",
            r"
          /**
           * @param root0
           * @param root0.foo
           * @param root0.bar
           * @param root0.bar.baz
           */
          function quux ({ foo, bar: { baz }}) {

          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           * @param root0
           * @param root0.foo
           * @param root0.bar.baz
           */
          function quux ({ foo, bar: { baz }}) {
          }
      ",
            r"
          /**
           * @param root0
           * @param root0.foo
           * @param root0.bar
           * @param root0.bar.baz
           */
          function quux ({ foo, bar: { baz }}) {
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux ({foo}, {bar}) {

          }
      ",
            r"
          /**
           *
           * @param arg0
           * @param arg0.foo
           * @param arg1
           * @param arg1.bar
           */
          function quux ({foo}, {bar}) {

          }
      ",
            Some(serde_json::json!([{"unnamedRootBase":["arg"]}])),
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux ({foo}, {bar}) {

          }
      ",
            r"
          /**
           *
           * @param arg
           * @param arg.foo
           * @param config0
           * @param config0.bar
           */
          function quux ({foo}, {bar}) {

          }
      ",
            Some(serde_json::json!([{"unnamedRootBase":["arg","config"]}])),
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux ({foo}, {bar}) {

          }
      ",
            r"
          /**
           *
           * @param arg
           * @param arg.foo
           */
          function quux ({foo}, {bar}) {

          }
      ",
            Some(serde_json::json!([{"enableRootFixer":false,"unnamedRootBase":["arg","config"]}])),
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux (foo, bar) {

          }
      ",
            r"
          /**
           *
           * @param foo
           * @param bar
           */
          function quux (foo, bar) {

          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           * @param foo
           */
          function quux (foo, bar) {

          }
      ",
            r"
          /**
           * @param foo
           * @param bar
           */
          function quux (foo, bar) {

          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           * @param bar
           */
          function quux (foo, bar, baz) {

          }
      ",
            r"
          /**
           * @param foo
           * @param bar
           * @param baz
           */
          function quux (foo, bar, baz) {

          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           * @param foo
           * @param bar
           */
          function quux (foo, bar, baz) {

          }
      ",
            r"
          /**
           * @param foo
           * @param bar
           * @param baz
           */
          function quux (foo, bar, baz) {

          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           * @param baz
           */
          function quux (foo, bar, baz) {

          }
      ",
            r"
          /**
           * @param foo
           * @param bar
           * @param baz
           */
          function quux (foo, bar, baz) {

          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           * @param
           */
          function quux (foo) {

          }
      ",
            r"
          /**
           * @arg foo
           * @param
           */
          function quux (foo) {

          }
      ",
            None,
            Some(serde_json::json!({"settings":{"jsdoc":{"tagNamePreference":{"param":"arg"}}}})),
        ),
        (
            r"
          /**
           * @override
           */
          function quux (foo) {

          }
      ",
            r"
          /**
           * @param foo
           * @override
           */
          function quux (foo) {

          }
      ",
            None,
            Some(serde_json::json!({"settings":{"jsdoc":{"overrideReplacesDocs":false}}})),
        ),
        (
            r"
          /**
           * @ignore
           */
          function quux (foo) {

          }
      ",
            r"
          /**
           * @param foo
           * @ignore
           */
          function quux (foo) {

          }
      ",
            None,
            Some(serde_json::json!({"settings":{"jsdoc":{"ignoreReplacesDocs":false}}})),
        ),
        (
            r"
          /**
           * @implements
           */
          function quux (foo) {

          }
      ",
            r"
          /**
           * @param foo
           * @implements
           */
          function quux (foo) {

          }
      ",
            None,
            Some(serde_json::json!({"settings":{"jsdoc":{"implementsReplacesDocs":false}}})),
        ),
        (
            r"
          /**
           * @augments
           */
          function quux (foo) {

          }
      ",
            r"
          /**
           * @param foo
           * @augments
           */
          function quux (foo) {

          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           * @extends
           */
          function quux (foo) {

          }
      ",
            r"
          /**
           * @param foo
           * @extends
           */
          function quux (foo) {

          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           * @override
           */
          class A {
            /**
             *
             */
            quux (foo) {

            }
          }
      ",
            r"
          /**
           * @override
           */
          class A {
            /**
             *
             * @param foo
             */
            quux (foo) {

            }
          }
      ",
            None,
            Some(serde_json::json!({"settings":{"jsdoc":{"overrideReplacesDocs":false}}})),
        ),
        (
            r"
          /**
           * @ignore
           */
          class A {
            /**
             *
             */
            quux (foo) {

            }
          }
      ",
            r"
          /**
           * @ignore
           */
          class A {
            /**
             *
             * @param foo
             */
            quux (foo) {

            }
          }
      ",
            None,
            Some(serde_json::json!({"settings":{"jsdoc":{"ignoreReplacesDocs":false}}})),
        ),
        (
            r"
          /**
           * @implements
           */
          class A {
            /**
             *
             */
            quux (foo) {

            }
          }
      ",
            r"
          /**
           * @implements
           */
          class A {
            /**
             *
             * @param foo
             */
            quux (foo) {

            }
          }
      ",
            None,
            Some(serde_json::json!({"settings":{"jsdoc":{"implementsReplacesDocs":false}}})),
        ),
        (
            r"
          /**
           * @augments
           */
          class A {
            /**
             *
             */
            quux (foo) {

            }
          }
      ",
            r"
          /**
           * @augments
           */
          class A {
            /**
             *
             * @param foo
             */
            quux (foo) {

            }
          }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           * @extends
           */
          class A {
            /**
             *
             */
            quux (foo) {

            }
          }
      ",
            r"
          /**
           * @extends
           */
          class A {
            /**
             *
             * @param foo
             */
            quux (foo) {

            }
          }
      ",
            None,
            None,
        ),
        (
            r"
        export class SomeClass {
          /**
           * @param property
           */
          constructor(private property: string, private foo: number) {}
        }
      ",
            r"
        export class SomeClass {
          /**
           * @param property
           * @param foo
           */
          constructor(private property: string, private foo: number) {}
        }
      ",
            None,
            None,
        ),
        (
            r"
      /**
       *
       */
      function quux ({bar, baz}, foo) {
      }
      ",
            r"
      /**
       *
       * @param root0
       * @param root0.bar
       * @param root0.baz
       * @param foo
       */
      function quux ({bar, baz}, foo) {
      }
      ",
            None,
            None,
        ),
        (
            r"
      /**
       *
       */
      function quux (foo, {bar, baz}) {
      }
      ",
            r"
      /**
       *
       * @param foo
       * @param root0
       * @param root0.bar
       * @param root0.baz
       */
      function quux (foo, {bar, baz}) {
      }
      ",
            None,
            None,
        ),
        (
            r"
      /**
       *
       */
      function quux ([bar, baz], foo) {
      }
      ",
            r#"
      /**
       *
       * @param root0
       * @param root0."0"
       * @param root0."1"
       * @param foo
       */
      function quux ([bar, baz], foo) {
      }
      "#,
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux (foo) {
          }
      ",
            r"
          /**
           *
           * @param foo
           */
          function quux (foo) {
          }
      ",
            Some(serde_json::json!([{"exemptedBy":["notPresent"]}])),
            None,
        ),
        (
            r"
          /**
           * @inheritdoc
           */
          function quux (foo) {

          }
      ",
            r"
          /**
           * @param foo
           * @inheritdoc
           */
          function quux (foo) {

          }
      ",
            Some(serde_json::json!([{"exemptedBy":[]}])),
            None,
        ),
        (
            r"
          /**
           * Assign the project to a list of employees.
           * @param {object[]} employees - The employees who are responsible for the project.
           * @param {string} employees[].name - The name of an employee.
           * @param {string} employees[].department - The employee's department.
           */
          function assign (employees, name) {

          };
      ",
            r"
          /**
           * Assign the project to a list of employees.
           * @param {object[]} employees - The employees who are responsible for the project.
           * @param {string} employees[].name - The name of an employee.
           * @param {string} employees[].department - The employee's department.
           * @param name
           */
          function assign (employees, name) {

          };
      ",
            None,
            None,
        ),
        (
            r"
          /**
           * @param baz
           * @param options
           */
          function quux (baz, {foo: bar}) {

          }
      ",
            r"
          /**
           * @param baz
           * @param options
           * @param options.foo
           */
          function quux (baz, {foo: bar}) {

          }
      ",
            None,
            None,
        ),
        (
            r"
      class Client {
        /**
         * Set collection data.
         * @param  {Object}   data                    The collection data object.
         * @param  {number}   data.last_modified
         * @param  {Object}   options            The options object.
         * @param  {Object}   [options.headers]       The headers object option.
         * @param  {Number}   [options.retry=0]       Number of retries to make
         *     when faced with transient errors.
         * @param  {Boolean}  [options.safe]          The safe option.
         * @param  {Boolean}  [options.patch]         The patch option.
         * @param  {Number}   [options.last_modified] The last_modified option.
         * @return {Promise<Object, Error>}
         */
        async setData(
          data: { last_modified?: number },
          options: {
            headers?: Record<string, string>;
            safe?: boolean;
            retry?: number;
            patch?: boolean;
            last_modified?: number;
            permissions?: [];
          } = {}
        ) {}
      }
      ",
            r"
      class Client {
        /**
         * Set collection data.
         * @param  {Object}   data                    The collection data object.
         * @param  {number}   data.last_modified
         * @param  {Object}   options            The options object.
         * @param  {Object}   [options.headers]       The headers object option.
         * @param  {Number}   [options.retry=0]       Number of retries to make
         *     when faced with transient errors.
         * @param  {Boolean}  [options.safe]          The safe option.
         * @param  {Boolean}  [options.patch]         The patch option.
         * @param  {Number}   [options.last_modified] The last_modified option.
         * @param options.permissions
         * @return {Promise<Object, Error>}
         */
        async setData(
          data: { last_modified?: number },
          options: {
            headers?: Record<string, string>;
            safe?: boolean;
            retry?: number;
            patch?: boolean;
            last_modified?: number;
            permissions?: [];
          } = {}
        ) {}
      }
      ",
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux (foo) {

          }
      ",
            r"
          /**
           *
           */
          function quux (foo) {

          }
      ",
            Some(serde_json::json!([{"enableFixer":false}])),
            None,
        ),
        (
            r"
      class Client {
        /**
         * Set collection data.
         * @return {Promise<Object, Error>}
         */
        async setData(
          data: { last_modified?: number }
        ) {}
      }
      ",
            r"
      class Client {
        /**
         * Set collection data.
         * @param data
         * @param data.last_modified
         * @return {Promise<Object, Error>}
         */
        async setData(
          data: { last_modified?: number }
        ) {}
      }
      ",
            None,
            None,
        ),
        (
            r"
      /**
       * @param cfg
       * @param cfg.num
       */
      function quux ({num, ...extra}) {
      }
      ",
            r"
      /**
       * @param cfg
       * @param cfg.num
       * @param cfg.extra
       */
      function quux ({num, ...extra}) {
      }
      ",
            Some(serde_json::json!([{"checkRestProperty":true}])),
            None,
        ),
        (
            r"
      /**
       * @param cfg
       * @param cfg.opts
       * @param cfg.opts.num
       */
      function quux ({opts: {num, ...extra}}) {
      }
      ",
            r"
      /**
       * @param cfg
       * @param cfg.opts
       * @param cfg.opts.num
       * @param cfg.opts.extra
       */
      function quux ({opts: {num, ...extra}}) {
      }
      ",
            Some(serde_json::json!([{"checkRestProperty":true}])),
            None,
        ),
        (
            r#"
      /**
       * @param {GenericArray} cfg
       * @param {number} cfg."0"
       */
      function baar ([a, ...extra]) {
        //
      }
      "#,
            r#"
      /**
       * @param {GenericArray} cfg
       * @param {number} cfg."0"
       * @param {...any} cfg."1"
       */
      function baar ([a, ...extra]) {
        //
      }
      "#,
            None,
            None,
        ),
        (
            r"
      /**
       * @param a
       */
      function baar (a, ...extra) {
        //
      }
      ",
            r"
      /**
       * @param a
       * @param {...any} extra
       */
      function baar (a, ...extra) {
        //
      }
      ",
            None,
            None,
        ),
        (
            r"
      /**
       * Converts an SVGRect into an object.
       * @param {SVGRect} bbox - a SVGRect
       */
      const bboxToObj = function ({x, y, width, height}) {
        return {x, y, width, height};
      };
      ",
            r"
      /**
       * Converts an SVGRect into an object.
       * @param {SVGRect} bbox - a SVGRect
       * @param bbox.x
       * @param bbox.y
       * @param bbox.width
       * @param bbox.height
       */
      const bboxToObj = function ({x, y, width, height}) {
        return {x, y, width, height};
      };
      ",
            Some(serde_json::json!([{"checkTypesPattern":"SVGRect"}])),
            None,
        ),
        (
            r"
      /**
       * Converts an SVGRect into an object.
       * @param {object} bbox - a SVGRect
       */
      const bboxToObj = function ({x, y, width, height}) {
        return {x, y, width, height};
      };
      ",
            r"
      /**
       * Converts an SVGRect into an object.
       * @param {object} bbox - a SVGRect
       * @param bbox.x
       * @param bbox.y
       * @param bbox.width
       * @param bbox.height
       */
      const bboxToObj = function ({x, y, width, height}) {
        return {x, y, width, height};
      };
      ",
            None,
            None,
        ),
        (
            r"
      module.exports = class GraphQL {
        /**
         * @param fetchOptions
         * @param cacheKey
         */
        fetch = ({ url, ...options }, cacheKey) => {
        }
      };
      ",
            r"
      module.exports = class GraphQL {
        /**
         * @param fetchOptions
         * @param fetchOptions.url
         * @param fetchOptions.options
         * @param cacheKey
         */
        fetch = ({ url, ...options }, cacheKey) => {
        }
      };
      ",
            Some(serde_json::json!([{"checkRestProperty":true}])),
            None,
        ),
        (
            r"
(function() {
	/**
	 * A function.
	 */
	function f(param) {
		return !param;
	}
})();
      ",
            r"
(function() {
	/**
	 * A function.
	 * @param param
	 */
	function f(param) {
		return !param;
	}
})();
      ",
            None,
            None,
        ),
        (
            r"
      /**
       * Description.
       * @param {Object} options
       * @param {Object} options.foo
       */
      function quux ({ foo: { bar } }) {}
      ",
            r"
      /**
       * Description.
       * @param {Object} options
       * @param {Object} options.foo
       * @param options.foo.bar
       */
      function quux ({ foo: { bar } }) {}
      ",
            None,
            None,
        ),
        (
            r"
      /**
       * Description.
       * @param {FooBar} options
       * @param {FooBar} options.foo
       */
      function quux ({ foo: { bar } }) {}
      ",
            r"
      /**
       * Description.
       * @param {FooBar} options
       * @param {FooBar} options.foo
       * @param options.foo.bar
       */
      function quux ({ foo: { bar } }) {}
      ",
            Some(serde_json::json!([{"checkTypesPattern":"FooBar"}])),
            None,
        ),
        (
            r"
      /**
       * Description.
       * @param {Object} options
       * @param {FooBar} foo
       */
      function quux ({ foo: { bar } }) {}
      ",
            r"
      /**
       * Description.
       * @param {Object} options
       * @param {FooBar} foo
       * @param options.foo
       * @param options.foo.bar
       */
      function quux ({ foo: { bar } }) {}
      ",
            None,
            None,
        ),
        (
            r"
      /**
       * Description.
       * @param {Object} options
       * @param options.foo
       */
      function quux ({ foo: { bar } }) {}
      ",
            r"
      /**
       * Description.
       * @param {Object} options
       * @param options.foo
       * @param options.foo.bar
       */
      function quux ({ foo: { bar } }) {}
      ",
            None,
            None,
        ),
        (
            r"
      /**
       * Description.
       * @param {object} options Options.
       * @param {object} options.foo A description.
       * @param {object} options.foo.bar
       */
      function foo({ foo: { bar: { baz } }}) {}
      ",
            r"
      /**
       * Description.
       * @param {object} options Options.
       * @param {object} options.foo A description.
       * @param {object} options.foo.bar
       * @param options.foo.bar.baz
       */
      function foo({ foo: { bar: { baz } }}) {}
      ",
            None,
            None,
        ),
        (
            r"
      /**
       * Returns a number.
       * @param {Object} props Props.
       * @param {Object} props.prop Prop.
       * @return {number} A number.
       */
      export function testFn1 ({ prop = { a: 1, b: 2 } }) {
      }
      ",
            r"
      /**
       * Returns a number.
       * @param {Object} props Props.
       * @param {Object} props.prop Prop.
       * @param props.prop.a
       * @param props.prop.b
       * @return {number} A number.
       */
      export function testFn1 ({ prop = { a: 1, b: 2 } }) {
      }
      ",
            Some(serde_json::json!([{"useDefaultObjectProperties":true}])),
            None,
        ),
        (
            r"
        /** Foo. */
        function foo(a, b, c) {}
      ",
            r"
        /**
         * Foo.
         * @param a
         * @param b
         * @param c
         */
        function foo(a, b, c) {}
      ",
            None,
            None,
        ),
        (
            r"
        class A {
          /**
           * @param root0
           * @param root0.foo
           */
          quux({ foo }, { bar }) {
            console.log(foo, bar);
          }
        }
      ",
            r"
        class A {
          /**
           * @param root0
           * @param root0.foo
           * @param root1
           * @param root1.bar
           */
          quux({ foo }, { bar }) {
            console.log(foo, bar);
          }
        }
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * Some desc.
         * @param a
         */
        function quux (a, b) {}
      ",
            r"
        /**
         * Some desc.
         * @param a
         * @param b
         */
        function quux (a, b) {}
      ",
            Some(serde_json::json!([{"ignoreWhenAllParamsMissing":true}])),
            None,
        ),
        (
            r"
          /**
           *
           */
          const quux = function quux (foo) {
          };
      ",
            r"
          /**
           *
           * @param foo
           */
          const quux = function quux (foo) {
          };
      ",
            Some(serde_json::json!([{"interfaceExemptsParamsCheck":true}])),
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux ({
            abc,
            def
          }) {
          }
      ",
            r"
          /**
           *
           * @param root0
           * @param root0.abc
           * @param root0.def
           */
          function quux ({
            abc,
            def
          }) {
          }
      ",
            Some(serde_json::json!([{"interfaceExemptsParamsCheck":true}])),
            None,
        ),
        (
            r"
          /**
           * @param foo
           * @param baz
           * @returns {number}
           */
          function quux (foo, bar, baz) {
            return foo + bar + baz;
          }
      ",
            r"
          /**
           * @param foo
           * @param bar
           * @param baz
           * @returns {number}
           */
          function quux (foo, bar, baz) {
            return foo + bar + baz;
          }
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @example
         * ```ts
         * app.use(checkResourceOwnership({ entryPoint: 'seller_product' }));
         * ```
         *
         * @example
         * ```ts
         * app.use(checkResourceOwnership({ entryPoint: 'service_zone' }));
         * ```
         *
         * @param options - configuration
         * @param options.entryPoint
         * @param options.filterField
         * @param options.paramIdField
         */
        export const checkResourceOwnership = ({ entryPoint, filterField, paramIdField, resourceId = () => '' }) => {};
      ",
            r"
        /**
         * @example
         * ```ts
         * app.use(checkResourceOwnership({ entryPoint: 'seller_product' }));
         * ```
         *
         * @example
         * ```ts
         * app.use(checkResourceOwnership({ entryPoint: 'service_zone' }));
         * ```
         *
         * @param options - configuration
         * @param options.entryPoint
         * @param options.filterField
         * @param options.paramIdField
         * @param options.resourceId
         */
        export const checkResourceOwnership = ({ entryPoint, filterField, paramIdField, resourceId = () => '' }) => {};
      ",
            None,
            None,
        ),
    ];

    Tester::new(RequireParam::NAME, RequireParam::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}
