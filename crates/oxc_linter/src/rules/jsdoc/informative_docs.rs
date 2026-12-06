use cow_utils::CowUtils;
use rustc_hash::{FxHashMap, FxHashSet};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

use oxc_ast::{
    AstKind,
    ast::{
        BindingPattern, Declaration, ExportDefaultDeclarationKind, Expression, FunctionType,
        PropertyKey, TSEnumMemberName, TSNamespaceDeclarationBody,
    },
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::{AstNode, JSDoc, JSDocTag, NodeId};
use oxc_span::{GetSpan, Span};
use oxc_syntax::{identifier::is_white_space, line_terminator::is_line_terminator};

use crate::{
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
    utils::{should_ignore_as_internal, should_ignore_as_private},
};

fn informative_docs_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("This description only repeats the name it describes.")
        .with_help("Describe what the name means or does instead of restating it.")
        .with_label(span)
}

fn informative_docs_tag_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("This tag description only repeats the name it describes.")
        .with_help("Describe what the name means or does instead of restating it.")
        .with_label(span)
}

#[derive(Debug, Default, Clone, Deserialize, JsonSchema)]
pub struct InformativeDocs(Box<InformativeDocsConfig>);

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct InformativeDocsConfig {
    /// Words to treat as synonyms (aliases) of each other.
    ///
    /// For example, with `{ "aliases": { "emoji": ["smiley", "winkey"] } }`,
    /// the description `A smiley/winkey.` on `let emoji` is reported.
    ///
    /// Defaults to `{ "a": ["an", "our"] }`.
    aliases: FxHashMap<String, Vec<String>>,
    /// Tags whose descriptions are not checked.
    ///
    /// For example, with `{ "excludedTags": ["category"] }`,
    /// `@category Types` on `function computeTypes(node) {}` is not reported.
    excluded_tags: Vec<String>,
    /// Words that are ignored when looking for one that adds meaning.
    ///
    /// Defaults to `["a", "an", "i", "in", "of", "s", "the"]`.
    useless_words: Vec<String>,
}

impl Default for InformativeDocsConfig {
    fn default() -> Self {
        Self {
            aliases: FxHashMap::from_iter([(
                "a".to_string(),
                vec!["an".to_string(), "our".to_string()],
            )]),
            excluded_tags: vec![],
            useless_words: ["a", "an", "i", "in", "of", "s", "the"]
                .into_iter()
                .map(String::from)
                .collect(),
        }
    }
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Reports JSDoc descriptions that only restate the name of the code they document.
    ///
    /// ### Why is this bad?
    ///
    /// A description such as `/** The user id. */` on `let userId` repeats what the
    /// name already says. It adds noise without telling the reader anything new.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// /** The user id. */
    /// let userId;
    ///
    /// /**
    ///  * @param {number} count - The count.
    ///  */
    /// function increment(count) {}
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// /** The unique identifier of the signed-in user. */
    /// let userId;
    ///
    /// /**
    ///  * @param {number} count - How many steps to move forward.
    ///  */
    /// function increment(count) {}
    /// ```
    InformativeDocs,
    jsdoc,
    pedantic,
    config = InformativeDocsConfig,
    version = "next",
    short_description = "Reports doc comments that only restate their attached name.",
);

impl Rule for InformativeDocs {
    fn from_configuration(value: Value) -> Result<Self, serde_json::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run_once(&self, ctx: &LintContext) {
        let settings = &ctx.settings().jsdoc;
        let source_text = ctx.source_text();

        let mut blocks = vec![];
        for comment in ctx.semantic().comments() {
            if !comment.is_block() {
                continue;
            }
            // Same as eslint-plugin-jsdoc's `/^\/\*\*\s/`.
            let text = ctx.source_range(comment.span);
            let Some(rest) = text.strip_prefix("/**") else { continue };
            if !rest.chars().next().is_some_and(is_js_whitespace) || text.len() < 5 {
                continue;
            }
            let content_span = Span::new(comment.span.start + 3, comment.span.end - 2);
            let jsdoc = JSDoc::new(ctx.source_range(content_span), content_span);
            if should_ignore_as_internal(&jsdoc, settings)
                || should_ignore_as_private(&jsdoc, settings)
            {
                continue;
            }
            blocks.push((comment.span, jsdoc, find_documented_position(source_text, comment.span)));
        }
        if blocks.is_empty() {
            return;
        }

        let positions =
            find_outermost_nodes(ctx, blocks.iter().filter_map(|(_, _, target)| target.as_ref()));

        let config = &self.0;
        for (comment_span, jsdoc, target) in &blocks {
            let node = target.as_ref().and_then(|target| target.resolve(&positions));
            let node =
                node.map(|id| ctx.nodes().get_node(id)).and_then(|node| documented_node(node, ctx));
            let mut node_names = vec![];
            if let Some(node) = node {
                collect_names_from_node(node, ctx, &mut node_names);
            }
            let node_words = node_names.iter().fold(vec![], |mut words, name| {
                split_words(name, &config.aliases, &mut words);
                words
            });

            // Block first, then tags, matching the location order ESLint reports in.
            if self.is_redundant(&jsdoc.comment().parsed(), "", &node_words) {
                ctx.diagnostic(informative_docs_diagnostic(*comment_span));
            }

            for tag in jsdoc.tags() {
                let tag_name = tag.kind.parsed();
                if config.excluded_tags.iter().any(|excluded| excluded == tag_name) {
                    continue;
                }
                let (name, description) = parse_tag_name_and_description(tag);
                if self.is_redundant(&description, &name, &node_words) {
                    let first_line = tag.comment().span_trimmed_first_line();
                    ctx.diagnostic(informative_docs_tag_diagnostic(
                        tag.kind.span.merge(first_line),
                    ));
                }
            }
        }
    }
}

impl InformativeDocs {
    /// Port of `are-docs-informative` (as called by eslint-plugin-jsdoc):
    /// the text is redundant when it is not blank and every word in it is part of a name,
    /// an alias of one, or a useless word.
    fn is_redundant(&self, text: &str, extra_name: &str, node_words: &[String]) -> bool {
        if text.trim_matches(is_js_whitespace).is_empty() {
            return false;
        }
        let config = &self.0;

        let mut words = vec![];
        split_words(text, &config.aliases, &mut words);
        let mut words = words.into_iter().collect::<FxHashSet<_>>();

        let mut name_words = vec![];
        split_words(extra_name, &config.aliases, &mut name_words);
        for word in name_words.iter().chain(node_words) {
            words.remove(word);
        }
        for word in &config.useless_words {
            words.remove(word);
        }
        words.is_empty()
    }
}

/// Splits text like `are-docs-informative`: non-letter/number/underscore characters separate
/// words, `camelCase` is split, words are lowercased and replaced by their aliases.
fn split_words(text: &str, aliases: &FxHashMap<String, Vec<String>>, out: &mut Vec<String>) {
    let mut word = String::new();
    let mut prev_lowercase = false;
    let mut push = |word: &mut String| {
        if word.is_empty() {
            return;
        }
        let lower = word.cow_to_lowercase().into_owned();
        word.clear();
        match aliases.get(&lower) {
            Some(alias) => out.extend(alias.iter().filter(|alias| !alias.is_empty()).cloned()),
            None => out.push(lower),
        }
    };
    for c in text.chars() {
        if !(c.is_alphabetic() || c.is_numeric() || c == '_') {
            push(&mut word);
            prev_lowercase = false;
            continue;
        }
        if prev_lowercase && c.is_uppercase() {
            push(&mut word);
        }
        prev_lowercase = c.is_lowercase();
        word.push(c);
    }
    push(&mut word);
}

/// Tags that `@es-joy/jsdoccomment` parses without a `{type}`.
const NO_TYPE_TAGS: [&str; 10] = [
    "default",
    "defaultvalue",
    "description",
    "example",
    "file",
    "fileoverview",
    "license",
    "overview",
    "see",
    "summary",
];

/// Tags that `@es-joy/jsdoccomment` parses without a name.
const NO_NAME_TAGS: [&str; 19] = [
    "access",
    "author",
    "default",
    "defaultvalue",
    "description",
    "example",
    "exception",
    "file",
    "fileoverview",
    "kind",
    "license",
    "overview",
    "return",
    "returns",
    "since",
    "summary",
    "throws",
    "version",
    "variation",
];

/// Splits a tag body into its name and description the way `comment-parser` does
/// with the tokenizers of `@es-joy/jsdoccomment`.
fn parse_tag_name_and_description(tag: &JSDocTag) -> (String, String) {
    let tag_name = tag.kind.parsed();
    let body = tag.comment().parsed_preserving_whitespace();
    let mut lines = body.split('\n').map(str::to_string).collect::<Vec<_>>();
    if lines.is_empty() {
        return (String::new(), String::new());
    }
    lines[0] = lines[0].trim_start_matches(is_js_whitespace).to_string();

    // Type tokenizer
    let mut first_line = 0;
    if !NO_TYPE_TAGS.contains(&tag_name) && lines[0].starts_with('{') {
        let mut depth = 0i32;
        let mut end = None;
        'outer: for (index, line) in lines.iter().enumerate() {
            for (offset, c) in line.char_indices() {
                match c {
                    '{' => depth += 1,
                    '}' => depth -= 1,
                    _ => {}
                }
                if depth == 0 {
                    end = Some((index, offset + 1));
                    break 'outer;
                }
            }
        }
        // `unpaired-curlies` is a critical problem: no name or description.
        let Some((index, offset)) = end else { return (String::new(), String::new()) };
        lines[index] = lines[index][offset..].trim_start_matches(is_js_whitespace).to_string();
        first_line = index;
    }

    // Name tokenizer (reads the first source line only)
    let mut name = String::new();
    if first_line == 0 {
        let source = lines[0].clone();
        if tag_name == "template" {
            if let Some(pos) = template_name_end(&source) {
                name = source[..pos].to_string();
                lines[0] = source[pos..].trim_start_matches(is_js_whitespace).to_string();
            } else {
                name = source;
                lines[0] = String::new();
            }
        } else if !NO_NAME_TAGS.contains(&tag_name) && !is_see_with_link(tag_name, &source) {
            match parse_name(&source) {
                Some((parsed_name, rest)) => {
                    name = parsed_name;
                    lines[0] = rest.trim_start_matches(is_js_whitespace).to_string();
                }
                // Critical problem: no name or description.
                None => return (String::new(), String::new()),
            }
        }
    }

    let description = lines[first_line..].join("\n");
    (name, description)
}

/// `comment-parser` name tokenizer. Returns `None` on a critical problem.
fn parse_name(source: &str) -> Option<(String, &str)> {
    let quoted_groups = source.split('"').collect::<Vec<_>>();
    if quoted_groups.len() > 1 && quoted_groups[0].is_empty() && quoted_groups.len() % 2 == 1 {
        let name = quoted_groups[1];
        return Some((name.to_string(), &source[name.len() + 2..]));
    }

    let mut brackets = 0i32;
    let mut end = source.len();
    for (offset, c) in source.char_indices() {
        if brackets == 0 && c.is_whitespace() {
            end = offset;
            break;
        }
        match c {
            '[' => brackets += 1,
            ']' => brackets -= 1,
            _ => {}
        }
    }
    if brackets != 0 {
        return None;
    }
    let token = &source[..end];
    let rest = &source[end..];
    if token.len() >= 2 && token.starts_with('[') && token.ends_with(']') {
        let inner = &token[1..token.len() - 1];
        let (name, default) = match inner.split_once('=') {
            Some((name, default)) => (name.trim(), Some(default.trim())),
            None => (inner.trim(), None),
        };
        if name.is_empty() {
            return None;
        }
        if let Some(default) = default {
            if default.is_empty() {
                return None;
            }
            let is_quoted =
                default.len() >= 2 && default.starts_with('"') && default.ends_with('"');
            let has_invalid_equals =
                default.match_indices('=').any(|(index, _)| !default[index + 1..].starts_with('>'));
            if !is_quoted && has_invalid_equals {
                return None;
            }
        }
        return Some((name.to_string(), rest));
    }
    Some((token.to_string(), rest))
}

/// `@template` name end: the first whitespace not preceded by whitespace or a comma
/// (`/(?<![\s,])\s/`), searched after the last `]` when the name is bracketed.
fn template_name_end(source: &str) -> Option<usize> {
    let search_from =
        if source.starts_with('[') && source.contains(']') { source.rfind(']')? } else { 0 };
    let mut prev: Option<char> = None;
    for (offset, c) in source[search_from..].char_indices() {
        if c.is_whitespace() && !prev.is_some_and(|prev| prev.is_whitespace() || prev == ',') {
            return Some(search_from + offset);
        }
        prev = Some(c);
    }
    None
}

/// `@see {@link ...}` has no name.
fn is_see_with_link(tag_name: &str, first_line: &str) -> bool {
    tag_name == "see"
        && first_line
            .match_indices("{@link")
            .any(|(index, _)| first_line[index + 6..].get(1..).is_some_and(|s| s.contains('}')))
}

fn is_js_whitespace(c: char) -> bool {
    is_white_space(c) || is_line_terminator(c)
}

/// Where the documented node of a JSDoc block starts, following
/// `findJSDocComment` from `@es-joy/jsdoccomment`.
struct DocumentedPosition {
    /// Start of a single `(` between the comment and the node.
    paren: Option<u32>,
    /// Start of the node.
    node: u32,
}

impl DocumentedPosition {
    fn resolve(&self, positions: &FxHashMap<u32, NodeId>) -> Option<NodeId> {
        self.paren
            .and_then(|paren| positions.get(&paren))
            .or_else(|| positions.get(&self.node))
            .copied()
    }
}

/// Skips whitespace and line comments after the JSDoc block, and at most one `(`.
/// Returns `None` when another block comment comes first, or when the block ends more than one
/// line before what follows it (the default `maxLines` of `1`).
fn find_documented_position(source_text: &str, comment_span: Span) -> Option<DocumentedPosition> {
    let bytes = source_text.as_bytes();
    let mut pos = comment_span.end as usize;
    let mut first = true;
    let mut paren = None;
    loop {
        let rest = &source_text[pos..];
        let trimmed = rest.trim_start_matches(is_js_whitespace);
        if first {
            let gap = &rest[..rest.len() - trimmed.len()];
            let mut line_breaks = 0;
            let mut chars = gap.chars().peekable();
            while let Some(c) = chars.next() {
                if is_line_terminator(c) {
                    if c == '\r' && chars.peek() == Some(&'\n') {
                        chars.next();
                    }
                    line_breaks += 1;
                }
            }
            if line_breaks > 1 {
                return None;
            }
            first = false;
        }
        pos += rest.len() - trimmed.len();
        if trimmed.starts_with("//") {
            pos += trimmed.find(is_line_terminator).unwrap_or(trimmed.len());
            continue;
        }
        if trimmed.starts_with("/*") {
            return None;
        }
        if paren.is_none() && bytes.get(pos) == Some(&b'(') {
            paren = Some(u32::try_from(pos).ok()?);
            pos += 1;
            continue;
        }
        if pos >= source_text.len() {
            return None;
        }
        return Some(DocumentedPosition { paren, node: u32::try_from(pos).ok()? });
    }
}

/// Maps each wanted start offset to the outermost node starting there,
/// like the first node to claim a comment in ESLint's pre-order traversal.
fn find_outermost_nodes<'p>(
    ctx: &LintContext,
    targets: impl Iterator<Item = &'p DocumentedPosition>,
) -> FxHashMap<u32, NodeId> {
    let mut wanted = FxHashSet::default();
    for target in targets {
        wanted.insert(target.node);
        if let Some(paren) = target.paren {
            wanted.insert(paren);
        }
    }
    let mut found = FxHashMap::default();
    for node in ctx.nodes().iter() {
        let kind = node.kind();
        if matches!(kind, AstKind::Program(_) | AstKind::ParenthesizedExpression(_)) {
            continue;
        }
        let start = kind.span().start;
        if wanted.contains(&start) {
            found.entry(start).or_insert(node.id());
        }
    }
    found
}

/// Adjusts the outermost node at the documented position to the node ESLint passes to the rule.
fn documented_node<'a, 'b>(
    node: &'b AstNode<'a>,
    ctx: &'b LintContext<'a>,
) -> Option<&'b AstNode<'a>> {
    let node = match node.kind() {
        AstKind::Decorator(_) => ctx.nodes().parent_node(node.id()),
        _ => node,
    };
    // A declaration inside `export` reduces to the export, which starts before the comment.
    let is_exportable = match node.kind() {
        AstKind::Function(func) => func.is_declaration(),
        AstKind::Class(class) => class.is_declaration(),
        AstKind::TSInterfaceDeclaration(_)
        | AstKind::TSTypeAliasDeclaration(_)
        | AstKind::TSEnumDeclaration(_) => true,
        _ => false,
    };
    if is_exportable
        && matches!(
            ctx.nodes().parent_kind(node.id()),
            AstKind::ExportDeclaration(_) | AstKind::ExportDefaultDeclaration(_)
        )
    {
        return None;
    }
    Some(node)
}

/// Port of eslint-plugin-jsdoc's `getNamesFromNode`.
fn collect_names_from_node<'a>(node: &AstNode<'a>, ctx: &LintContext<'a>, out: &mut Vec<&'a str>) {
    match node.kind() {
        AstKind::MethodDefinition(_)
        | AstKind::PropertyDefinition(_)
        | AstKind::AccessorProperty(_) => {
            // `node.parent.parent` is the class.
            let class_body = ctx.nodes().parent_node(node.id());
            if let AstKind::Class(class) = ctx.nodes().parent_kind(class_body.id())
                && let Some(id) = &class.id
            {
                out.push(id.name.as_str());
            }
            let key = match node.kind() {
                AstKind::MethodDefinition(method) => &method.key,
                AstKind::PropertyDefinition(property) => &property.key,
                AstKind::AccessorProperty(property) => &property.key,
                _ => unreachable!(),
            };
            push_key_name(key, out);
        }
        AstKind::Class(class) => {
            if let Some(id) = &class.id {
                out.push(id.name.as_str());
            }
        }
        AstKind::Function(func) => {
            if func.r#type != FunctionType::TSEmptyBodyFunctionExpression
                && let Some(id) = &func.id
            {
                out.push(id.name.as_str());
            }
        }
        AstKind::TSEnumDeclaration(decl) => out.push(decl.id.name.as_str()),
        AstKind::TSEnumMember(member) => {
            if let TSEnumMemberName::Identifier(id) = &member.id {
                out.push(id.name.as_str());
            }
        }
        AstKind::TSInterfaceDeclaration(decl) => out.push(decl.id.name.as_str()),
        AstKind::TSTypeAliasDeclaration(decl) => out.push(decl.id.name.as_str()),
        AstKind::TSNamespaceDeclaration(decl) => push_namespace_name(decl, out),
        AstKind::TSGlobalDeclaration(_) => out.push("global"),
        AstKind::ExportDeclaration(decl) => push_declaration_names(&decl.declaration, out),
        AstKind::ExportDefaultDeclaration(decl) => match &decl.declaration {
            ExportDefaultDeclarationKind::FunctionDeclaration(func) => {
                if let Some(id) = &func.id {
                    out.push(id.name.as_str());
                }
            }
            ExportDefaultDeclarationKind::ClassDeclaration(class) => {
                if let Some(id) = &class.id {
                    out.push(id.name.as_str());
                }
            }
            ExportDefaultDeclarationKind::TSInterfaceDeclaration(decl) => {
                out.push(decl.id.name.as_str());
            }
            expr => {
                if let Some(expr) = expr.as_expression() {
                    push_expression_names(expr, out);
                }
            }
        },
        AstKind::VariableDeclaration(decl) => {
            if let Some(declarator) = decl.declarations.first() {
                push_declarator_names(declarator, out);
            }
        }
        AstKind::VariableDeclarator(declarator) => push_declarator_names(declarator, out),
        // ESTree `Property`, in object literals and destructuring patterns.
        AstKind::ObjectProperty(property) => push_key_name(&property.key, out),
        AstKind::ObjectMethodProperty(property) => push_key_name(&property.key, out),
        AstKind::BindingProperty(property) => push_key_name(&property.key, out),
        AstKind::AssignmentTargetPropertyProperty(property) => push_key_name(&property.name, out),
        AstKind::AssignmentTargetPropertyIdentifier(property) => {
            out.push(property.binding.name.as_str());
        }
        AstKind::IdentifierReference(ident) => out.push(ident.name.as_str()),
        AstKind::BindingIdentifier(ident) => out.push(ident.name.as_str()),
        AstKind::IdentifierName(ident) => out.push(ident.name.as_str()),
        AstKind::FormalParameter(param) => {
            // An ESTree `Identifier` parameter; defaults and parameter properties are other nodes.
            if param.initializer.is_none()
                && param.accessibility.is_none()
                && !param.readonly
                && !param.r#override
                && let BindingPattern::BindingIdentifier(ident) = &param.pattern
            {
                out.push(ident.name.as_str());
            }
        }
        _ => {}
    }
}

fn push_declaration_names<'a>(declaration: &Declaration<'a>, out: &mut Vec<&'a str>) {
    match declaration {
        Declaration::VariableDeclaration(decl) => {
            if let Some(declarator) = decl.declarations.first() {
                push_declarator_names(declarator, out);
            }
        }
        Declaration::FunctionDeclaration(func) => {
            if let Some(id) = &func.id {
                out.push(id.name.as_str());
            }
        }
        Declaration::ClassDeclaration(class) => {
            if let Some(id) = &class.id {
                out.push(id.name.as_str());
            }
        }
        Declaration::TSTypeAliasDeclaration(decl) => out.push(decl.id.name.as_str()),
        Declaration::TSInterfaceDeclaration(decl) => out.push(decl.id.name.as_str()),
        Declaration::TSEnumDeclaration(decl) => out.push(decl.id.name.as_str()),
        Declaration::TSNamespaceDeclaration(decl) => push_namespace_name(decl, out),
        Declaration::TSGlobalDeclaration(_) => out.push("global"),
        Declaration::TSExternalModuleDeclaration(_) | Declaration::TSImportEqualsDeclaration(_) => {
        }
    }
}

/// `namespace A.B {}` has a `TSQualifiedName` id in ESTree, which has no names.
fn push_namespace_name<'a>(
    decl: &oxc_ast::ast::TSNamespaceDeclaration<'a>,
    out: &mut Vec<&'a str>,
) {
    if matches!(decl.body, TSNamespaceDeclarationBody::TSModuleBlock(_)) {
        out.push(decl.id.name.as_str());
    }
}

fn push_declarator_names<'a>(
    declarator: &oxc_ast::ast::VariableDeclarator<'a>,
    out: &mut Vec<&'a str>,
) {
    if let BindingPattern::BindingIdentifier(id) = &declarator.id {
        out.push(id.name.as_str());
    }
    if let Some(init) = &declarator.init {
        push_expression_names(init, out);
    }
}

fn push_expression_names<'a>(expr: &Expression<'a>, out: &mut Vec<&'a str>) {
    match expr.without_parentheses() {
        Expression::Identifier(ident) => out.push(ident.name.as_str()),
        Expression::FunctionExpression(func) => {
            if let Some(id) = &func.id {
                out.push(id.name.as_str());
            }
        }
        Expression::ClassExpression(class) => {
            if let Some(id) = &class.id {
                out.push(id.name.as_str());
            }
        }
        _ => {}
    }
}

/// An ESTree `Identifier` key, computed or not.
fn push_key_name<'a>(key: &PropertyKey<'a>, out: &mut Vec<&'a str>) {
    match key {
        PropertyKey::StaticIdentifier(ident) => out.push(ident.name.as_str()),
        PropertyKey::Identifier(ident) => out.push(ident.name.as_str()),
        _ => {}
    }
}

#[test]
fn test() {
    use std::path::PathBuf;

    use crate::tester::Tester;
    use serde_json::json;

    let ts = || Some(PathBuf::from("test.ts"));

    let pass = vec![
        (
            "
        /**   */
        let myValue = 3;
      ",
            None,
            None,
            None,
        ),
        (
            "
        /** count */
        let myValue = 3;
      ",
            None,
            None,
            None,
        ),
        (
            "
        /** Informative info user id. */
        let userId: string;
      ",
            None,
            None,
            ts(),
        ),
        (
            "
        let myValue,
          /** count value **/
          count = 3;
      ",
            None,
            None,
            None,
        ),
        (
            "
        /**
         * Does X Y Z work.
         */
        function foo() {}
      ",
            None,
            None,
            None,
        ),
        (
            "
        const value = {
          /**
           * the truthiness of the prop.
           */
          prop: true,
        }
      ",
            None,
            None,
            None,
        ),
        (
            "
        const value = {
          /**
           * the truthiness of the prop.
           */
          ['prop']: true,
        }
      ",
            None,
            None,
            None,
        ),
        (
            "
        /**
         * abc def ghi
         */
        const abc = function def() {}
      ",
            None,
            None,
            None,
        ),
        (
            "
        /**
         * name extra
         */
        class Name {}
      ",
            None,
            None,
            None,
        ),
        (
            "
        /**
         * abc name extra
         */
        const abc = class Name {}
      ",
            None,
            None,
            None,
        ),
        (
            "
        class Abc {
          /** ghi */
          def;
        }
      ",
            None,
            None,
            ts(),
        ),
        (
            "
        class Abc {
          /** ghi */
          accessor def;
        }
      ",
            None,
            None,
            ts(),
        ),
        (
            "
        class Abc {
          /** ghi */
          def() {}
        }
      ",
            None,
            None,
            ts(),
        ),
        // Disabled: these eslint-plugin-jsdoc cases put `abstract` members in a non-abstract
        // `class`, which oxc rejects with TS1244/TS1253 (as `tsc` does), so the file is never
        // linted. The same cases with `abstract class` follow.
        // (
        //     "
        // class Abc {
        //   /** ghi */
        //   abstract accessor def;
        // }
        // ",
        //     None,
        //     None,
        //     ts(),
        // ),
        // (
        //     "
        // class Abc {
        //   /** ghi */
        //   abstract def();
        // }
        // ",
        //     None,
        //     None,
        //     ts(),
        // ),
        // (
        //     "
        // class Abc {
        //   /** ghi */
        //   abstract def;
        // }
        // ",
        //     None,
        //     None,
        //     ts(),
        // ),
        (
            "
        abstract class Abc {
          /** ghi */
          abstract accessor def;
        }
      ",
            None,
            None,
            ts(),
        ),
        (
            "
        abstract class Abc {
          /** ghi */
          abstract def();
        }
      ",
            None,
            None,
            ts(),
        ),
        (
            "
        abstract class Abc {
          /** ghi */
          abstract def;
        }
      ",
            None,
            None,
            ts(),
        ),
        (
            "
        /** abc */
        namespace Def {}
      ",
            None,
            None,
            ts(),
        ),
        (
            "
        class Abc {
          /** ghi */
          def();
          def() {}
        }
      ",
            None,
            None,
            ts(),
        ),
        (
            "
        /** abc */
        declare function def();
      ",
            None,
            None,
            ts(),
        ),
        (
            "
        /** abc */
        enum Def {}
      ",
            None,
            None,
            ts(),
        ),
        (
            "
        enum Abc {
          /** def */
          ghi,
        }
      ",
            None,
            None,
            ts(),
        ),
        (
            "
        /** abc */
        interface Def {}
      ",
            None,
            None,
            ts(),
        ),
        (
            "
        /** abc */
        type Def = {};
      ",
            None,
            None,
            ts(),
        ),
        // eslint-plugin-jsdoc lists this case twice.
        (
            "
        /** abc */
        type Def = {};
      ",
            None,
            None,
            ts(),
        ),
        (
            "
        /**
         * count
         *
         * @description increment value
         */
        let value = 3;
      ",
            None,
            None,
            None,
        ),
        (
            "
        /**
         * count
         *
         * @unknownTag - increment value
         */
        let value = 3;
      ",
            None,
            None,
            None,
        ),
        (
            "
        /**
         * @other param - takes one two
         */
        function takesOne(param) {}
      ",
            None,
            None,
            None,
        ),
        (
            "
        /**
         * takes abc param
         */
        function takesOne(param) {}
      ",
            None,
            None,
            None,
        ),
        (
            "
        /**
         * @class
         *
         * @param {number} value - Some useful text
         */
        function MyAmazingThing(value) {}
      ",
            None,
            None,
            None,
        ),
        (
            "
        /**
         * My option.
         * @default {}
         */
      ",
            Some(json!([{ "excludedTags": ["default"] }])),
            None,
            None,
        ),
        (
            "
        /**
         * The
         */
      ",
            Some(json!([{ "uselessWords": ["an"] }])),
            None,
            None,
        ),
        // Default `aliases` map `a` to `an` and `our`, and only `an` is a useless word.
        (
            "
        /** A foo. */
        let foo;
      ",
            None,
            None,
            None,
        ),
        // Blank line between the block and the declaration: the block documents nothing.
        (
            "
        /** foo */

        let foo;
      ",
            None,
            None,
            None,
        ),
        // `ignorePrivate`
        (
            "
        /**
         * foo
         * @private
         */
        let foo;
      ",
            None,
            Some(json!({ "settings": { "jsdoc": { "ignorePrivate": true } } })),
            None,
        ),
    ];

    let fail = vec![
        (
            "
        /** the  */
        let myValue = 3;
      ",
            None,
            None,
            None,
        ),
        (
            "
        /** The user id. */
        let userId: string;
      ",
            None,
            None,
            ts(),
        ),
        (
            "
        /** the my value */
        let myValue = 3;
      ",
            None,
            None,
            None,
        ),
        (
            "
        /** value **/
        let myValue,
          count = 3;
      ",
            None,
            None,
            None,
        ),
        (
            "
        let myValue,
          /** count **/
          count = 3;
      ",
            None,
            None,
            None,
        ),
        (
            "
        /**
         * the foo.
         */
        function foo() {}
      ",
            None,
            None,
            None,
        ),
        (
            "
        /**
         * the value foo.
         */
        const value = function foo() {}
      ",
            None,
            None,
            None,
        ),
        (
            "
        const value = {
          /**
           * the  prop.
           */
          prop: true,
        }
      ",
            None,
            None,
            None,
        ),
        (
            "
        /**
         * name
         */
        class Name {}
      ",
            None,
            None,
            None,
        ),
        (
            "
        /**
         * abc def
         */
        const abc = class Def {}
      ",
            None,
            None,
            None,
        ),
        (
            "
        class Abc {
          /** the abc def! */
          def;
        }
      ",
            None,
            None,
            ts(),
        ),
        (
            "
        const _ = class Abc {
          /** the abc def! */
          def;
        }
      ",
            None,
            None,
            ts(),
        ),
        (
            "
        class Abc {
          /** the abc def! */
          def() {};
        }
      ",
            None,
            None,
            ts(),
        ),
        (
            "
        class Abc {
          /** def */
          accessor def;
        }
      ",
            None,
            None,
            ts(),
        ),
        (
            "
        class Abc {
          /** def */
          def() {}
        }
      ",
            None,
            None,
            ts(),
        ),
        // Disabled: these eslint-plugin-jsdoc cases put `abstract` members in a non-abstract
        // `class`, which oxc rejects with TS1244/TS1253 (as `tsc` does), so the file is never
        // linted. The same cases with `abstract class` follow.
        // (
        //     "
        // class Abc {
        //   /** def */
        //   abstract accessor def;
        // }
        // ",
        //     None,
        //     None,
        //     ts(),
        // ),
        // (
        //     "
        // class Abc {
        //   /** def */
        //   abstract def();
        // }
        // ",
        //     None,
        //     None,
        //     ts(),
        // ),
        // (
        //     "
        // class Abc {
        //   /** def */
        //   abstract def;
        // }
        // ",
        //     None,
        //     None,
        //     ts(),
        // ),
        (
            "
        abstract class Abc {
          /** def */
          abstract accessor def;
        }
      ",
            None,
            None,
            ts(),
        ),
        (
            "
        abstract class Abc {
          /** def */
          abstract def();
        }
      ",
            None,
            None,
            ts(),
        ),
        (
            "
        abstract class Abc {
          /** def */
          abstract def;
        }
      ",
            None,
            None,
            ts(),
        ),
        (
            "
        /** abc */
        namespace Abc {}
      ",
            None,
            None,
            ts(),
        ),
        (
            "
        class Abc {
          /** def */
          def();
          def() {}
        }
      ",
            None,
            None,
            ts(),
        ),
        (
            "
        /** abc */
        declare function abc();
      ",
            None,
            None,
            ts(),
        ),
        (
            "
        /** abc */
        enum Abc {}
      ",
            None,
            None,
            ts(),
        ),
        (
            "
        enum Abc {
          /** def */
          def,
        }
      ",
            None,
            None,
            ts(),
        ),
        (
            "
        /** def */
        interface Def {}
      ",
            None,
            None,
            ts(),
        ),
        (
            "
        /** def */
        type Def = {};
      ",
            None,
            None,
            ts(),
        ),
        (
            "
        /**
         * count
         *
         * @description the value
         */
        let value = 3;
      ",
            None,
            None,
            None,
        ),
        (
            "
        /** @param {number} param - the param */
        function takesOne(param) {}
      ",
            None,
            None,
            None,
        ),
        (
            "
        /** @other param - takes one */
        function takesOne(param) {}
      ",
            None,
            None,
            None,
        ),
        (
            "
        /**
         * takes one
         * @other param - takes one
         */
        function takesOne(param) {}
      ",
            None,
            None,
            None,
        ),
        (
            "
        /**
         * - takes one
         * @other param - takes one
         */
        function takesOne(param) {}
      ",
            None,
            None,
            None,
        ),
        (
            "
        /** A smiley/winkey. */
        let emoji;
      ",
            Some(json!([{ "aliases": { "emoji": ["smiley", "winkey"] } }])),
            None,
            None,
        ),
        (
            r"
        /**
         * package name from path
         */
        export function packageNameFromPath(path) {
          const base = basename(path);
          return /^v\d+(\.\d+)?$/.exec(base) || /^ts\d\.\d/.exec(base) ? basename(dirname(path)) : base;
        }
      ",
            None,
            None,
            None,
        ),
        (
            r"
        /**
         * package name from path
         */
        export default function packageNameFromPath(path) {
          const base = basename(path);
          return /^v\d+(\.\d+)?$/.exec(base) || /^ts\d\.\d/.exec(base) ? basename(dirname(path)) : base;
        }
      ",
            None,
            None,
            None,
        ),
        (
            "
        const value = {
          /** the handler */
          handler() {},
        }
      ",
            None,
            None,
            None,
        ),
        // A description with no words is not informative.
        (
            "
        /** @param foo - */
        function bar(foo) {}
      ",
            None,
            None,
            None,
        ),
    ];

    Tester::new(InformativeDocs::NAME, InformativeDocs::PLUGIN, pass, fail).test_and_snapshot();
}
