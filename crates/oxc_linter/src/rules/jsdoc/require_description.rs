use rustc_hash::FxHashSet;
use schemars::JsonSchema;
use serde::Deserialize;

use oxc_ast::{
    AstKind,
    ast::{
        ClassType, Comment, FunctionType, MethodDefinitionKind, MethodDefinitionType,
        ObjectMethodKind, PropertyDefinitionType,
    },
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::JSDoc;
use oxc_span::{GetSpan, Span};

use crate::{
    AstNode,
    config::JSDocContext,
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
};

fn require_description_diagnostic(message: String, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(message)
        .with_help("Describe what the documented code does.")
        .with_label(span)
}

#[derive(Debug, Default, Clone, Deserialize)]
pub struct RequireDescription(Box<RequireDescriptionConfig>);

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
struct RequireDescriptionConfig {
    /// Whether to check JSDoc blocks of class constructors.
    check_constructors: bool,
    /// Whether to check JSDoc blocks of getters.
    check_getters: bool,
    /// Whether to check JSDoc blocks of setters.
    check_setters: bool,
    /// The node types whose JSDoc blocks are checked, such as `ClassDeclaration`.
    /// Use `any` to check every JSDoc block.
    /// Each entry may also be an object with a `context` property.
    ///
    /// Defaults to `settings.jsdoc.contexts`, then to `ArrowFunctionExpression`,
    /// `FunctionDeclaration`, `FunctionExpression` and `TSDeclareFunction`.
    ///
    /// Only plain node type names are supported. Entries with a `comment` selector
    /// and compound AST selectors never match.
    contexts: Option<Vec<JSDocContext>>,
    /// Whether a block description (`body`), a `@description` tag (`tag`),
    /// or either of them (`any`) satisfies the rule.
    description_style: DescriptionStyle,
    /// Tags whose presence exempts the JSDoc block from the rule.
    exempted_by: Vec<String>,
}

impl Default for RequireDescriptionConfig {
    fn default() -> Self {
        Self {
            check_constructors: true,
            check_getters: true,
            check_setters: true,
            contexts: None,
            description_style: DescriptionStyle::Body,
            exempted_by: vec!["inheritDoc".to_string(), "inheritdoc".to_string()],
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
enum DescriptionStyle {
    #[default]
    Body,
    Tag,
    Any,
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Requires that all functions (and optionally other node types) have a description,
    /// either as a block description or as a `@description` tag.
    ///
    /// ### Why is this bad?
    ///
    /// A description explains the purpose of the documented code.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// /**
    ///  * @param {number} value
    ///  */
    /// function quux(value) {}
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// /**
    ///  * Does something useful.
    ///  * @param {number} value
    ///  */
    /// function quux(value) {}
    /// ```
    RequireDescription,
    jsdoc,
    style,
    config = RequireDescriptionConfig,
    version = "next",
    short_description = "Requires that all functions have a description.",
);

const DEFAULT_CONTEXTS: [&str; 4] =
    ["ArrowFunctionExpression", "FunctionDeclaration", "FunctionExpression", "TSDeclareFunction"];

impl Rule for RequireDescription {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run_once(&self, ctx: &LintContext) {
        if !ctx.semantic().comments().iter().any(|comment| is_jsdoc_block(comment, ctx)) {
            return;
        }

        let configured = self.0.contexts.as_deref().or(ctx.settings().jsdoc.contexts.as_deref());
        let contexts: FxHashSet<&str> = match configured {
            Some(contexts) => contexts.iter().filter_map(JSDocContext::context).collect(),
            None => DEFAULT_CONTEXTS.into_iter().collect(),
        };
        if contexts.is_empty() {
            return;
        }

        let check_any = contexts.contains("any");
        let mut checked = FxHashSet::default();
        for node in ctx.nodes().iter() {
            if matches!(node.kind(), AstKind::Program(_)) {
                continue;
            }
            if !check_any && estree_type(node).is_none_or(|ty| !contexts.contains(ty)) {
                continue;
            }
            let Some(comment) = find_jsdoc_comment(node, ctx) else { continue };
            if checked.insert(comment.span.start) {
                self.check(comment, Some(node), ctx);
            }
        }

        if check_any {
            for comment in ctx.semantic().comments() {
                if is_jsdoc_block(comment, ctx) && !checked.contains(&comment.span.start) {
                    self.check(comment, None, ctx);
                }
            }
        }
    }
}

impl RequireDescription {
    fn check<'a>(&self, comment: &Comment, node: Option<&AstNode<'a>>, ctx: &LintContext<'a>) {
        let config = &self.0;
        let settings = &ctx.settings().jsdoc;
        let jsdoc = parse_jsdoc(comment, ctx);
        if self.avoid_docs(&jsdoc, node, ctx) {
            return;
        }

        let block_span = Span::sized(comment.span.start, 3);
        let style = config.description_style;

        let mut is_blocked = false;
        if let Some(message) =
            settings.blocked_tag_message("description", "Unexpected tag `@description`")
        {
            if !has_tag(&jsdoc, "description") {
                return;
            }
            if style == DescriptionStyle::Tag {
                let span = jsdoc
                    .tags()
                    .iter()
                    .find(|tag| tag.kind.parsed() == "description")
                    .map_or(block_span, |tag| tag.kind.span);
                ctx.diagnostic(require_description_diagnostic(message.to_string(), span));
                return;
            }
            is_blocked = true;
        }
        let tag_name =
            if is_blocked { "description" } else { settings.resolve_tag_name("description") };

        if style != DescriptionStyle::Tag {
            if !jsdoc.comment().parsed().trim().is_empty() {
                return;
            }
            if style == DescriptionStyle::Body {
                let message = jsdoc
                    .tags()
                    .iter()
                    .map(|tag| tag.kind.parsed())
                    .find(|name| matches!(*name, "desc" | "description"))
                    .map_or_else(
                        || "Missing JSDoc block description.".to_string(),
                        |name| format!("Remove the @{name} tag to leave a plain block description or add additional description text above the @{name} line."),
                    );
                ctx.diagnostic(require_description_diagnostic(message, block_span));
                return;
            }
        }

        let mut description_tags = jsdoc
            .tags()
            .iter()
            .filter(|tag| !is_blocked && tag.kind.parsed() == tag_name)
            .peekable();
        if description_tags.peek().is_none() {
            let message = if style == DescriptionStyle::Any {
                format!("Missing JSDoc block description or @{tag_name} declaration.")
            } else {
                format!("Missing JSDoc @{tag_name} declaration.")
            };
            ctx.diagnostic(require_description_diagnostic(message, block_span));
            return;
        }
        for tag in description_tags {
            if tag.comment().parsed().trim().is_empty() {
                ctx.diagnostic(require_description_diagnostic(
                    format!("Missing JSDoc @{tag_name} description."),
                    tag.kind.span,
                ));
            }
        }
    }

    fn avoid_docs<'a>(
        &self,
        jsdoc: &JSDoc,
        node: Option<&AstNode<'a>>,
        ctx: &LintContext<'a>,
    ) -> bool {
        let config = &self.0;
        let settings = &ctx.settings().jsdoc;

        // Tags on the enclosing class also replace the docs.
        let class_jsdoc = node
            .and_then(|node| {
                std::iter::once(node)
                    .chain(ctx.nodes().ancestors(node.id()))
                    .find(|node| matches!(node.kind(), AstKind::Class(_)))
            })
            .and_then(|class| find_jsdoc_comment(class, ctx))
            .map(|comment| parse_jsdoc(comment, ctx));
        let replaces_docs = |name: &str| {
            has_tag(jsdoc, name) || class_jsdoc.as_ref().is_some_and(|doc| has_tag(doc, name))
        };
        if (settings.ignore_replaces_docs && replaces_docs("ignore"))
            || (settings.override_replaces_docs && replaces_docs("override"))
            || (settings.implements_replaces_docs && replaces_docs("implements"))
            || (settings.augments_extends_replaces_docs
                && (replaces_docs("augments") || replaces_docs("extends")))
        {
            return true;
        }

        let parent_kind = node.map(|node| ctx.nodes().parent_kind(node.id()));
        let is_constructor = node.is_some_and(|node| {
            matches!(node.kind(), AstKind::MethodDefinition(method) if method.kind == MethodDefinitionKind::Constructor)
        }) || matches!(parent_kind, Some(AstKind::MethodDefinition(method)) if method.kind == MethodDefinitionKind::Constructor);
        if !config.check_constructors
            && (is_constructor || has_tag(jsdoc, "class") || has_tag(jsdoc, "constructor"))
        {
            return true;
        }
        let (is_getter, is_setter) = match parent_kind {
            Some(AstKind::MethodDefinition(method)) => {
                (method.kind == MethodDefinitionKind::Get, method.kind == MethodDefinitionKind::Set)
            }
            Some(AstKind::ObjectMethodProperty(property)) => {
                (property.kind == ObjectMethodKind::Get, property.kind == ObjectMethodKind::Set)
            }
            _ => (false, false),
        };
        if (is_getter && !config.check_getters) || (is_setter && !config.check_setters) {
            return true;
        }

        jsdoc
            .tags()
            .iter()
            .any(|tag| config.exempted_by.iter().any(|name| tag.kind.parsed() == name))
    }
}

fn has_tag(jsdoc: &JSDoc, name: &str) -> bool {
    jsdoc.tags().iter().any(|tag| tag.kind.parsed().eq_ignore_ascii_case(name))
}

fn parse_jsdoc<'a>(comment: &Comment, ctx: &LintContext<'a>) -> JSDoc<'a> {
    let span = Span::new(comment.span.start + 3, comment.span.end - 2);
    JSDoc::new(ctx.source_range(span), span)
}

/// A block comment that starts with `/**` followed by whitespace.
fn is_jsdoc_block(comment: &Comment, ctx: &LintContext) -> bool {
    comment.is_block()
        && ctx
            .source_range(comment.span)
            .strip_prefix("/**")
            .is_some_and(|rest| rest.starts_with(char::is_whitespace))
}

/// The ESTree node type used to match `contexts` entries.
fn estree_type(node: &AstNode) -> Option<&'static str> {
    Some(match node.kind() {
        AstKind::Function(func) => match func.r#type {
            FunctionType::FunctionDeclaration => "FunctionDeclaration",
            FunctionType::FunctionExpression => "FunctionExpression",
            FunctionType::TSDeclareFunction => "TSDeclareFunction",
            FunctionType::TSEmptyBodyFunctionExpression => "TSEmptyBodyFunctionExpression",
        },
        AstKind::ArrowFunctionExpression(_) => "ArrowFunctionExpression",
        AstKind::Class(class) => match class.r#type {
            ClassType::ClassDeclaration => "ClassDeclaration",
            ClassType::ClassExpression => "ClassExpression",
        },
        AstKind::MethodDefinition(method) => match method.r#type {
            MethodDefinitionType::MethodDefinition => "MethodDefinition",
            MethodDefinitionType::TSAbstractMethodDefinition => "TSAbstractMethodDefinition",
        },
        AstKind::PropertyDefinition(property) => match property.r#type {
            PropertyDefinitionType::PropertyDefinition => "PropertyDefinition",
            PropertyDefinitionType::TSAbstractPropertyDefinition => "TSAbstractPropertyDefinition",
        },
        AstKind::AccessorProperty(_) => "AccessorProperty",
        AstKind::ObjectProperty(_) | AstKind::ObjectMethodProperty(_) => "Property",
        AstKind::ObjectExpression(_) => "ObjectExpression",
        AstKind::VariableDeclaration(_) => "VariableDeclaration",
        AstKind::VariableDeclarator(_) => "VariableDeclarator",
        AstKind::ExpressionStatement(_) => "ExpressionStatement",
        AstKind::AssignmentExpression(_) => "AssignmentExpression",
        AstKind::CallExpression(_) => "CallExpression",
        AstKind::NewExpression(_) => "NewExpression",
        AstKind::ReturnStatement(_) => "ReturnStatement",
        AstKind::ExportDeclaration(_)
        | AstKind::ExportNamedDeclaration(_)
        | AstKind::ExportFromDeclaration(_) => "ExportNamedDeclaration",
        AstKind::ExportDefaultDeclaration(_) => "ExportDefaultDeclaration",
        AstKind::ExportAllDeclaration(_) => "ExportAllDeclaration",
        AstKind::TSInterfaceDeclaration(_) => "TSInterfaceDeclaration",
        AstKind::TSTypeAliasDeclaration(_) => "TSTypeAliasDeclaration",
        AstKind::TSEnumDeclaration(_) => "TSEnumDeclaration",
        AstKind::TSEnumMember(_) => "TSEnumMember",
        AstKind::TSNamespaceDeclaration(_) | AstKind::TSGlobalDeclaration(_) => {
            "TSModuleDeclaration"
        }
        AstKind::TSPropertySignature(_) => "TSPropertySignature",
        AstKind::TSMethodSignature(_) => "TSMethodSignature",
        AstKind::TSFunctionType(_) => "TSFunctionType",
        _ => return None,
    })
}

/// Port of `getJSDocComment` from `@es-joy/jsdoccomment`, which `eslint-plugin-jsdoc`
/// uses to find the JSDoc block of a node.
fn find_jsdoc_comment<'a, 'c>(
    node: &'c AstNode<'a>,
    ctx: &'c LintContext<'a>,
) -> Option<&'c Comment> {
    let node = reduced_node(node, ctx);
    let source = ctx.source_text();

    let mut start = decorated_start(node);
    let comment = loop {
        let token_end = skip_whitespace_backward(source, start);
        let (mut token_end, mut paren_end) = (token_end, None);
        if source[..token_end as usize].ends_with('(') {
            paren_end = Some(token_end);
            token_end = skip_whitespace_backward(source, token_end - 1);
        }
        let comment = ctx.semantic().comments_range(..token_end).next_back()?;
        if comment.span.end != token_end {
            return None;
        }
        if comment.is_line() {
            start = comment.span.start;
            continue;
        }
        break (comment, paren_end, start);
    };
    let (comment, paren_end, start) = comment;
    if !is_jsdoc_block(comment, ctx) {
        return None;
    }
    let token_end = paren_end.unwrap_or(comment.span.end);
    let lines = source[token_end as usize..start as usize].matches('\n').count();
    (lines <= 1).then_some(comment)
}

fn decorated_start(node: &AstNode) -> u32 {
    let decorators = match node.kind() {
        AstKind::Class(class) => class.decorators.first(),
        AstKind::MethodDefinition(method) => method.decorators.first(),
        AstKind::PropertyDefinition(property) => property.decorators.first(),
        AstKind::AccessorProperty(property) => property.decorators.first(),
        _ => None,
    };
    decorators.map_or(node.span().start, |decorator| decorator.span.start.min(node.span().start))
}

fn skip_whitespace_backward(source: &str, end: u32) -> u32 {
    let trimmed = source[..end as usize].trim_end();
    u32::try_from(trimmed.len()).unwrap_or(end)
}

/// Port of `getReducedASTNode` from `@es-joy/jsdoccomment`: the node whose leading
/// comment is the JSDoc block of `node`.
fn reduced_node<'a, 'b>(node: &'b AstNode<'a>, ctx: &'b LintContext<'a>) -> &'b AstNode<'a> {
    let nodes = ctx.nodes();
    let parent_of = |node: &AstNode| {
        nodes
            .ancestors(node.id())
            .find(|node| !matches!(node.kind(), AstKind::ParenthesizedExpression(_)))
    };
    match estree_type(node) {
        Some(
            "TSInterfaceDeclaration"
            | "TSTypeAliasDeclaration"
            | "TSEnumDeclaration"
            | "ClassDeclaration"
            | "FunctionDeclaration",
        ) => match parent_of(node) {
            Some(parent) if is_export(parent) => parent,
            _ => node,
        },
        Some(
            "TSDeclareFunction"
            | "ClassExpression"
            | "ObjectExpression"
            | "ArrowFunctionExpression"
            | "TSEmptyBodyFunctionExpression"
            | "FunctionExpression",
        ) => {
            let Some(mut parent) = parent_of(node) else { return node };
            if matches!(parent.kind(), AstKind::CallExpression(_) | AstKind::NewExpression(_)) {
                return node;
            }
            if has_comment_before(node, ctx, true) || has_comment_before(node, ctx, false) {
                return node;
            }
            loop {
                if has_comment_before(parent, ctx, false)
                    || estree_type(parent).is_some_and(|ty| ty.contains("Function"))
                    || is_allowable_comment_node(parent)
                {
                    break;
                }
                match parent_of(parent) {
                    Some(next) => parent = next,
                    None => return node,
                }
            }
            if matches!(parent.kind(), AstKind::Program(_))
                || estree_type(parent) == Some("FunctionDeclaration")
            {
                return node;
            }
            match parent_of(parent) {
                Some(grandparent) if estree_type(grandparent) == Some("ExportNamedDeclaration") => {
                    grandparent
                }
                _ => parent,
            }
        }
        _ => node,
    }
}

fn is_export(node: &AstNode) -> bool {
    matches!(
        estree_type(node),
        Some("ExportNamedDeclaration" | "ExportDefaultDeclaration" | "ExportAllDeclaration")
    )
}

fn is_allowable_comment_node(node: &AstNode) -> bool {
    matches!(
        node.kind(),
        AstKind::AssignmentPattern(_)
            | AstKind::VariableDeclaration(_)
            | AstKind::ExpressionStatement(_)
            | AstKind::MethodDefinition(_)
            | AstKind::ObjectProperty(_)
            | AstKind::ObjectMethodProperty(_)
            | AstKind::PropertyDefinition(_)
            | AstKind::ExportDefaultDeclaration(_)
            | AstKind::ReturnStatement(_)
    )
}

/// Whether a comment directly precedes the node. With `skip_parens`, only a block
/// comment before any opening parentheses counts.
fn has_comment_before(node: &AstNode, ctx: &LintContext, skip_parens: bool) -> bool {
    let source = ctx.source_text();
    let mut end = skip_whitespace_backward(source, node.span().start);
    if skip_parens {
        while source[..end as usize].ends_with('(') {
            end = skip_whitespace_backward(source, end - 1);
        }
    }
    ctx.semantic()
        .comments_range(..end)
        .next_back()
        .is_some_and(|comment| comment.span.end == end && (!skip_parens || comment.is_block()))
}

#[test]
fn test() {
    use crate::tester::Tester;
    use serde_json::json;

    let pass = vec![
        (
            "
          /**
           *
           */
      ",
            None,
            None,
        ),
        (
            "
          /**
           * @description
           * // arbitrary description content
           */
          function quux () {

          }
      ",
            Some(json!([{"descriptionStyle": "tag"}])),
            None,
        ),
        (
            "
          /**
           * @description
           * quux(); // does something useful
           */
          function quux () {

          }
      ",
            Some(json!([{"descriptionStyle": "tag"}])),
            None,
        ),
        (
            "
          /**
           * @description <caption>Valid usage</caption>
           * quux(); // does something useful
           *
           * @description <caption>Invalid usage</caption>
           * quux('random unwanted arg'); // results in an error
           */
          function quux () {

          }
      ",
            Some(json!([{"descriptionStyle": "tag"}])),
            None,
        ),
        (
            "
          /**
           *
           */
          class quux {

          }
      ",
            Some(json!([{"descriptionStyle": "tag"}])),
            None,
        ),
        (
            "
          /**
           *
           */
          function quux () {

          }
      ",
            Some(json!([{"contexts": ["ClassDeclaration"]}])),
            None,
        ),
        (
            "
          /**
           * @type {MyCallback}
           */
          function quux () {

          }
      ",
            Some(json!([{"exemptedBy": ["type"]}])),
            None,
        ),
        (
            "
          /**
           *
           */
          interface quux {

          }
      ",
            Some(json!([{"descriptionStyle": "tag"}])),
            None,
        ),
        (
            "
          interface quux {
            /**
             * If the thing should be checked.
             */
            checked?: boolean
          }
      ",
            Some(json!([{"contexts": ["TSPropertySignature"]}])),
            None,
        ),
        (
            "
          /**
           *
           */
          var quux = class {

          };
      ",
            Some(json!([{"descriptionStyle": "tag"}])),
            None,
        ),
        (
            "
          /**
           *
           */
          var quux = {

          };
      ",
            Some(json!([{"descriptionStyle": "tag"}])),
            None,
        ),
        (
            "
          /**
           * Has an implicit description
           */
          function quux () {

          }
      ",
            Some(json!([{"descriptionStyle": "body"}])),
            None,
        ),
        (
            "
          /**
           * Has an implicit description
           */
          function quux () {

          }
      ",
            None,
            None,
        ),
        (
            "
          /**
           * Has an implicit description
           */
          function quux () {

          }
      ",
            Some(json!([{"descriptionStyle": "any"}])),
            None,
        ),
        (
            "
          /**
           * @description Has an explicit description
           */
          function quux () {

          }
      ",
            Some(json!([{"descriptionStyle": "any"}])),
            None,
        ),
        (
            "
        /**
         *
         */
        function quux () {

        }
      ",
            None,
            Some(json!({"settings": {"jsdoc": {"tagNamePreference": {"description": false}}}})),
        ),
        (
            "
        class TestClass {
          /**
           * Test.
           */
          constructor() { }
        }
        ",
            None,
            None,
        ),
        (
            "
        class TestClass {
          /**
           *
           */
          constructor() { }
        }
        ",
            Some(json!([{"checkConstructors": false}])),
            None,
        ),
        (
            "
      class TestClass {
        /**
         * Test.
         */
        get Test() { }
      }
      ",
            None,
            None,
        ),
        (
            "
      class TestClass {
        /**
         *
         */
        get Test() { }
      }
      ",
            Some(json!([{"checkGetters": false}])),
            None,
        ),
        (
            "
      class TestClass {
        /**
         * Test.
         */
        set Test(value) { }
      }
      ",
            None,
            None,
        ),
        (
            "
      class TestClass {
        /**
         *
         */
        set Test(value) { }
      }
      ",
            Some(json!([{"checkSetters": false}])),
            None,
        ),
        (
            "
          /**
           * Multi
           * line
           */
          function quux () {

          }
      ",
            None,
            None,
        ),
        (
            "
          /** Single line */
          function quux () {

          }
      ",
            None,
            None,
        ),
        (
            "
          /** @description something */
          function quux () {

          }
      ",
            Some(json!([{"descriptionStyle": "tag"}])),
            None,
        ),
        (
            "
          /**
           * @implements {Bar}
           */
          class quux {

          }
      ",
            Some(
                json!([{"contexts": [{"comment": "JsdocBlock[postDelimiter=/\\s{4}/]:has(JsdocTag[rawType=\"class\"])", "context": "ClassDeclaration"}], "descriptionStyle": "tag"}]),
            ),
            Some(json!({"settings": {"jsdoc": {"implementsReplacesDocs": false}}})),
        ),
        (
            "
          /**
           * Has some
           *   description already.
           */
          class quux {

          }
      ",
            Some(
                json!([{"contexts": [{"comment": "JsdocBlock[postDelimiter=\"\"]:has(JsdocTag[rawType=\"{Bar}\"])", "context": "ClassDeclaration"}], "descriptionStyle": "tag"}]),
            ),
            None,
        ),
        (
            "
          /**
           * Has some
           *   description already.
           */
          class quux {

          }
      ",
            Some(
                json!([{"contexts": [{"comment": "JsdocBlock[postDelimiter=\"\"]:has(JsdocTag[rawType=\"{Bar}\"])", "context": "any"}], "descriptionStyle": "tag"}]),
            ),
            None,
        ),
        (
            "
          /**
           * Has some
           *   description already.
           */
      ",
            Some(
                json!([{"contexts": [{"comment": "JsdocBlock[postDelimiter=\"\"]:has(JsdocTag[rawType=\"{Bar}\"])", "context": "any"}], "descriptionStyle": "tag"}]),
            ),
            None,
        ),
    ];

    let fail = vec![
        (
            "
          /**
           *
           */
          function quux () {

          }
      ",
            Some(json!([{"descriptionStyle": "tag"}])),
            None,
        ),
        (
            "
          /**
           *
           */
          function quux () {

          }
      ",
            Some(json!([{"descriptionStyle": "any"}])),
            None,
        ),
        (
            "
          /**
           *
           */
          function quux () {

          }
      ",
            Some(json!([{"descriptionStyle": "body"}])),
            None,
        ),
        (
            "
          /**
           * @desc Not a blank description
           */
          function quux () {

          }
      ",
            Some(json!([{"descriptionStyle": "body"}])),
            None,
        ),
        (
            "
          /**
           * @description Not a blank description
           */
          function quux () {

          }
      ",
            Some(json!([{"descriptionStyle": "body"}])),
            None,
        ),
        (
            "
          /**
           *
           */
          class quux {

          }
      ",
            Some(json!([{"contexts": ["ClassDeclaration"], "descriptionStyle": "tag"}])),
            None,
        ),
        (
            "
          /**
           *
           */
          class quux {

          }
      ",
            Some(json!([{"descriptionStyle": "tag"}])),
            Some(json!({"settings": {"jsdoc": {"contexts": ["ClassDeclaration"]}}})),
        ),
        (
            "
          /**
           *
           */
      ",
            Some(json!([{"contexts": ["any"], "descriptionStyle": "tag"}])),
            None,
        ),
        (
            "
          /**
           * @description
           */
          function quux () {

          }
      ",
            Some(json!([{"descriptionStyle": "tag"}])),
            None,
        ),
        (
            "
          /**
           *
           */
          interface quux {

          }
      ",
            Some(json!([{"contexts": ["TSInterfaceDeclaration"], "descriptionStyle": "tag"}])),
            None,
        ),
        (
            "
          /**
           *
           */
          var quux = class {

          };
      ",
            Some(json!([{"contexts": ["ClassExpression"], "descriptionStyle": "tag"}])),
            None,
        ),
        (
            "
          /**
           *
           */
          var quux = {

          };
      ",
            Some(json!([{"contexts": ["ObjectExpression"], "descriptionStyle": "tag"}])),
            None,
        ),
        (
            "
          /**
           * @someDesc
           */
          function quux () {

          }
      ",
            Some(json!([{"descriptionStyle": "tag"}])),
            Some(
                json!({"settings": {"jsdoc": {"tagNamePreference": {"description": {"message": "Please avoid `{{tagName}}`; use `{{replacement}}` instead", "replacement": "someDesc"}}}}}),
            ),
        ),
        (
            "
          /**
           * @description
           */
          function quux () {

          }
      ",
            Some(json!([{"descriptionStyle": "tag"}])),
            Some(json!({"settings": {"jsdoc": {"tagNamePreference": {"description": false}}}})),
        ),
        (
            "
          /**
           * @description
           */
          function quux () {

          }
      ",
            Some(json!([{"descriptionStyle": "any"}])),
            Some(json!({"settings": {"jsdoc": {"tagNamePreference": {"description": false}}}})),
        ),
        (
            "
          /**
           *
           */
          function quux () {
          }
      ",
            Some(json!([{"exemptedBy": ["notPresent"]}])),
            None,
        ),
        (
            "
        class TestClass {
          /**
           *
           */
          constructor() { }
        }
        ",
            None,
            None,
        ),
        (
            "
        class TestClass {
          /**
           *
           */
          constructor() { }
        }
        ",
            Some(json!([{"checkConstructors": true}])),
            None,
        ),
        (
            "
      class TestClass {
        /**
         *
         */
        get Test() { }
      }
      ",
            None,
            None,
        ),
        (
            "
      class TestClass {
        /**
         *
         */
        get Test() { }
      }
      ",
            Some(json!([{"checkGetters": true}])),
            None,
        ),
        (
            "
      class TestClass {
        /**
         *
         */
        set Test(value) { }
      }
      ",
            None,
            None,
        ),
        (
            "
      class TestClass {
        /**
         *
         */
        set Test(value) { }
      }
      ",
            Some(json!([{"checkSetters": true}])),
            None,
        ),
        (
            "
      /**
       *
       */
      class Foo {
          /**
           *
           */
          constructor() {}

          /**
           *
           */
          bar() {}
      }
      ",
            Some(json!([{"checkConstructors": false, "contexts": ["MethodDefinition"]}])),
            None,
        ),
        (
            "
        app.use(
          /** @type {express.ErrorRequestHandler} */
          (err, req, res, next) => {
            // foo
          }
        );
      ",
            None,
            None,
        ),
        (
            "
        app.use(
          /** @type {express.ErrorRequestHandler} */
          (
            (err, req, res, next) => {
              // foo
            }
          )
        );
      ",
            None,
            None,
        ),
        (
            "
        /** @type {TreeViewItemData[]} */
        this.treeViewSelection = [];
      ",
            Some(json!([{"contexts": ["AssignmentExpression"]}])),
            None,
        ),
        // Disabled: esquery `comment` selectors in `contexts` are not supported.
        // (
        // "
        //           /**
        //            * @implements {Bar}
        //            */
        //           class quux {
        //
        //           }
        //       ",
        // Some(json!([{"contexts": [{"comment": "JsdocBlock[postDelimiter=\"\"]:has(JsdocTag[rawType=\"Bar\"])", "context": "ClassDeclaration"}], "descriptionStyle": "tag"}])),
        // Some(json!({"settings": {"jsdoc": {"implementsReplacesDocs": false}}})),
        // ),
        // Disabled: esquery `comment` selectors in `contexts` are not supported.
        // (
        // "
        //           /**
        //            * Has some
        //            *   description already.
        //            * @implements {Bar}
        //            */
        //           class quux {
        //
        //           }
        //       ",
        // Some(json!([{"contexts": [{"comment": "JsdocBlock[postDelimiter=\"\"]:has(JsdocTag[rawType=\"Bar\"])", "context": "ClassDeclaration"}], "descriptionStyle": "tag"}])),
        // Some(json!({"settings": {"jsdoc": {"implementsReplacesDocs": false}}})),
        // ),
        // Disabled: esquery `comment` selectors in `contexts` are not supported.
        // (
        // "
        //           /**
        //            * @implements {Bar
        //            *   | Foo}
        //            */
        //           class quux {
        //
        //           }
        //       ",
        // Some(json!([{"contexts": [{"comment": "JsdocBlock[postDelimiter=\"\"]:has(JsdocTypeUnion > JsdocTypeName[value=\"Bar\"]:nth-child(1))", "context": "ClassDeclaration"}], "descriptionStyle": "tag"}])),
        // Some(json!({"settings": {"jsdoc": {"implementsReplacesDocs": false}}})),
        // ),
        // Disabled: esquery `comment` selectors in `contexts` are not supported.
        // (
        // "
        //           /**
        //            * @implements {Bar}
        //            */
        //           class quux {
        //
        //           }
        //       ",
        // Some(json!([{"contexts": [{"comment": "JsdocBlock[postDelimiter=\"\"]:has(JsdocTag[tag=\"implements\"])", "context": "ClassDeclaration"}], "descriptionStyle": "tag"}])),
        // Some(json!({"settings": {"jsdoc": {"implementsReplacesDocs": false}}})),
        // ),
        // Disabled: esquery `comment` selectors in `contexts` are not supported.
        // (
        // "
        //           /**
        //            * @implements {Bar}
        //            */
        //           class quux {
        //
        //           }
        //       ",
        // Some(json!([{"contexts": [{"comment": "JsdocBlock[postDelimiter=\"\"]:has(JsdocTag[tag=\"implements\"])", "context": "any"}], "descriptionStyle": "tag"}])),
        // Some(json!({"settings": {"jsdoc": {"implementsReplacesDocs": false}}})),
        // ),
    ];

    Tester::new(RequireDescription::NAME, RequireDescription::PLUGIN, pass, fail)
        .test_and_snapshot();
}
