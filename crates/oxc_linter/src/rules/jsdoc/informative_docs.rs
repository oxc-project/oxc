use cow_utils::CowUtils;

use rustc_hash::FxHashMap;
use schemars::JsonSchema;
use serde::Deserialize;

use oxc_ast::{
    AstKind,
    ast::{
        BindingIdentifier, BindingPattern, Declaration, ExportDefaultDeclarationKind, Expression,
        PropertyKey, TSEnumMemberName, VariableDeclarator,
    },
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::{AstNode, JSDoc, JSDocTag};
use oxc_span::{GetSpan, Span};

use crate::{
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
    utils::{should_ignore_as_internal, should_ignore_as_private},
};

fn uninformative_description_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("This description only repeats the name it describes.").with_label(span)
}

fn uninformative_tag_description_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("This tag description only repeats the name it describes.").with_label(span)
}

fn default_aliases() -> FxHashMap<String, Vec<String>> {
    FxHashMap::from_iter([("a".to_string(), vec!["an".to_string(), "our".to_string()])])
}

fn default_useless_words() -> Vec<String> {
    ["a", "an", "i", "in", "of", "s", "the"].map(String::from).to_vec()
}

#[derive(Debug, Default, Clone, Deserialize)]
pub struct InformativeDocs(Box<InformativeDocsConfig>);

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct InformativeDocsConfig {
    /// Words that are treated as synonyms (aliases) of the key word when comparing against
    /// the documented name.
    #[serde(default = "default_aliases")]
    aliases: FxHashMap<String, Vec<String>>,

    /// Tags whose descriptions are not checked.
    #[serde(default)]
    excluded_tags: Vec<String>,

    /// Words that are ignored when looking for one that adds meaning.
    #[serde(default = "default_useless_words")]
    useless_words: Vec<String>,
}

impl Default for InformativeDocsConfig {
    fn default() -> Self {
        Self {
            aliases: default_aliases(),
            excluded_tags: Vec::new(),
            useless_words: default_useless_words(),
        }
    }
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Reports JSDoc blocks and tag descriptions that only restate the name of
    /// the entity they are attached to, without adding any information.
    ///
    /// ### Why is this bad?
    ///
    /// Documentation that merely repeats the name it describes forces a reader to
    /// consult the implementation anyway, so it adds maintenance cost without
    /// adding value.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// /** The user id. */
    /// let userId;
    ///
    /// /**
    ///  * The value.
    ///  * @param {number} value - The value.
    ///  */
    /// function value(value) {}
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// /** count */
    /// let myValue = 3;
    ///
    /// /**
    ///  * Does X Y Z work.
    ///  */
    /// function foo() {}
    /// ```
    ///
    /// ### Options
    ///
    /// ```json
    /// {
    ///     "aliases": { "a": ["an", "our"] },
    ///     "excludedTags": [],
    ///     "uselessWords": ["a", "an", "i", "in", "of", "s", "the"]
    /// }
    /// ```
    ///
    /// - `aliases`: words that are treated as synonyms of the key word when comparing
    ///   against the documented name. Values provided here replace the defaults.
    /// - `excludedTags`: tags whose descriptions are not checked.
    /// - `uselessWords`: words that are ignored when looking for one that adds meaning.
    ///   Values provided here replace the defaults.
    ///
    /// This rule also honors the `ignorePrivate` and `ignoreInternal` JSDoc plugin
    /// settings. Like upstream, a JSDoc block is only considered attached to the node
    /// it documents when at most one line break separates them (the default
    /// `maxLines: 1` behavior); blocks that are farther away are checked without a
    /// documented name.
    InformativeDocs,
    jsdoc,
    style,
    config = InformativeDocsConfig,
    version = "1.97.0",
    short_description =
        "Reports JSDoc blocks and tag descriptions that only restate the name they describe.",
);

impl Rule for InformativeDocs {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run_once(&self, ctx: &LintContext) {
        if ctx.jsdoc().iter_all().next().is_none() {
            return;
        }

        let source_text = ctx.source_text();
        let settings = &ctx.settings().jsdoc;
        let nodes = ctx.nodes();
        let jsdoc_finder = ctx.jsdoc();

        let mut names_by_jsdoc: FxHashMap<u32, Vec<&str>> = FxHashMap::default();
        for node in nodes.iter() {
            if !nodes.flags(node.id()).has_jsdoc() {
                continue;
            }
            let Some(jsdoc) = jsdoc_finder.get_one_by_node(nodes, node) else {
                continue;
            };

            let node_start = node.kind().span().start;
            if !is_within_max_lines(source_text, jsdoc.comment_span().end, node_start) {
                continue;
            }

            let names = names_from_node(ctx, node);
            if names.is_empty() {
                continue;
            }

            names_by_jsdoc.entry(jsdoc.span.start).or_insert(names);
        }

        let mut word_buf = String::new();
        let mut node_name_words = Vec::new();
        let mut tag_name_words = Vec::new();

        for jsdoc in jsdoc_finder
            .iter_all()
            .filter(|jsdoc| !should_ignore_as_internal(jsdoc, settings))
            .filter(|jsdoc| !should_ignore_as_private(jsdoc, settings))
        {
            let names = names_by_jsdoc.get(&jsdoc.span.start).map_or(&[][..], Vec::as_slice);
            self.check_jsdoc(
                ctx,
                jsdoc,
                names,
                &mut word_buf,
                &mut node_name_words,
                &mut tag_name_words,
            );
        }
    }
}

impl InformativeDocs {
    fn check_jsdoc(
        &self,
        ctx: &LintContext,
        jsdoc: &JSDoc,
        names: &[&str],
        word_buf: &mut String,
        node_name_words: &mut Vec<String>,
        tag_name_words: &mut Vec<String>,
    ) {
        let source_text = ctx.source_text();

        node_name_words.clear();
        for name in names {
            collect_words(name, &self.0.aliases, word_buf, node_name_words);
        }

        let block_comment = jsdoc.comment();
        if !self.has_informative_word(
            block_comment.span.source_text(source_text),
            node_name_words,
            &[],
            word_buf,
        ) && !block_comment.parsed().is_empty()
        {
            ctx.diagnostic(uninformative_description_diagnostic(jsdoc.comment_span()));
        }

        for tag in jsdoc.tags() {
            let tag_name = tag.kind.parsed();
            if tag_name == "example"
                || self.0.excluded_tags.iter().any(|excluded| excluded == tag_name)
            {
                continue;
            }

            let (name_part, comment_part) = if is_nameless_untyped_tag(tag_name, tag, source_text) {
                (None, tag.comment())
            } else if is_nameless_typed_tag(tag_name) {
                (None, tag.type_comment().1)
            } else {
                let (_, name_part, comment_part) = tag.type_name_comment();
                (name_part.map(|name| name.parsed()), comment_part)
            };

            tag_name_words.clear();
            if let Some(name) = name_part {
                collect_words(name, &self.0.aliases, word_buf, tag_name_words);
            }

            if !self.has_informative_word(
                comment_part.span.source_text(source_text),
                node_name_words,
                tag_name_words,
                word_buf,
            ) && !comment_part.parsed().is_empty()
            {
                ctx.diagnostic(uninformative_tag_description_diagnostic(
                    comment_part.span_trimmed_first_line(),
                ));
            }
        }
    }

    /// Returns `true` if `raw` introduces at least one word that is not part of
    /// `node_name_words`, `tag_name_words`, or `useless_words`.
    ///
    /// Mirrors `are-docs-informative`: words are split on any character other than
    /// letters, numbers and `_`, and on `camelCase` boundaries, then compared
    /// case-insensitively.
    fn has_informative_word(
        &self,
        raw: &str,
        node_name_words: &[String],
        tag_name_words: &[String],
        word_buf: &mut String,
    ) -> bool {
        if raw.is_empty() {
            return false;
        }
        for_each_word(raw, &self.0.aliases, word_buf, |word| {
            !self.0.useless_words.iter().any(|useless| useless == word)
                && !node_name_words.iter().any(|name| name == word)
                && !tag_name_words.iter().any(|name| name == word)
        })
    }
}

fn collect_words(
    text: &str,
    aliases: &FxHashMap<String, Vec<String>>,
    buf: &mut String,
    out: &mut Vec<String>,
) {
    for_each_word(text, aliases, buf, |word| {
        out.push(word.to_owned());
        false
    });
}

fn for_each_word<F: FnMut(&str) -> bool>(
    text: &str,
    aliases: &FxHashMap<String, Vec<String>>,
    buf: &mut String,
    mut on_word: F,
) -> bool {
    buf.clear();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if !c.is_alphanumeric() && c != '_' {
            if flush_word(buf, aliases, &mut on_word) {
                return true;
            }
            continue;
        }
        if c.is_lowercase() && chars.peek().is_some_and(|next| next.is_uppercase()) {
            buf.push(c);
            if flush_word(buf, aliases, &mut on_word) {
                return true;
            }
            continue;
        }
        buf.push(c);
    }
    flush_word(buf, aliases, &mut on_word)
}

fn flush_word<F: FnMut(&str) -> bool>(
    buf: &mut String,
    aliases: &FxHashMap<String, Vec<String>>,
    on_word: &mut F,
) -> bool {
    if buf.is_empty() {
        return false;
    }
    let matched = if buf.is_ascii() {
        buf.make_ascii_lowercase();
        match aliases.get(buf.as_str()) {
            Some(synonyms) => {
                synonyms.iter().any(|synonym| !synonym.is_empty() && on_word(synonym))
            }
            None => on_word(buf.as_str()),
        }
    } else {
        let lowercased = buf.cow_to_lowercase();
        match aliases.get(lowercased.as_ref()) {
            Some(synonyms) => {
                synonyms.iter().any(|synonym| !synonym.is_empty() && on_word(synonym))
            }
            None => on_word(lowercased.as_ref()),
        }
    };
    buf.clear();
    matched
}

/// Mirrors `@es-joy/jsdoccomment`'s `parseComment`: some tags are parsed without a
/// name (`defaultNoNames`), with their body being the whole description.
fn is_nameless_untyped_tag(kind: &str, tag: &JSDocTag<'_>, source_text: &str) -> bool {
    (kind == "see" && tag.comment().span.source_text(source_text).contains("{@link"))
        || matches!(
            kind,
            "default"
                | "defaultvalue"
                | "description"
                | "file"
                | "fileoverview"
                | "license"
                | "overview"
                | "summary"
        )
}

fn is_nameless_typed_tag(kind: &str) -> bool {
    matches!(
        kind,
        "access"
            | "author"
            | "exception"
            | "kind"
            | "return"
            | "returns"
            | "since"
            | "throws"
            | "version"
            | "variation"
    )
}

/// Whether at most one line break (upstream's default `maxLines`) separates the JSDoc
/// block from the node it documents, allowing intervening non-JSDoc comments with no
/// blank lines between them.
fn is_within_max_lines(source_text: &str, comment_end: u32, node_start: u32) -> bool {
    let Some(between) = source_text.get(comment_end as usize..node_start as usize) else {
        return false;
    };
    let bytes = between.as_bytes();
    let mut index = 0;
    let mut newlines = 0u8;
    while index < bytes.len() {
        match bytes[index] {
            b'\n' => {
                newlines += 1;
                if newlines > 1 {
                    return false;
                }
                index += 1;
            }
            b'\r' => {
                newlines += 1;
                if newlines > 1 {
                    return false;
                }
                index += 1;
                if bytes.get(index) == Some(&b'\n') {
                    index += 1;
                }
            }
            b'/' if bytes.get(index + 1) == Some(&b'/') => {
                index += 2;
                while index < bytes.len() && !matches!(bytes[index], b'\n' | b'\r') {
                    index += 1;
                }
                newlines = 0;
            }
            b'/' if bytes.get(index + 1) == Some(&b'*') => {
                index += 2;
                while index + 1 < bytes.len() && !(bytes[index] == b'*' && bytes[index + 1] == b'/')
                {
                    index += 1;
                }
                index = (index + 2).min(bytes.len());
                newlines = 0;
            }
            _ => {
                index += 1;
            }
        }
    }
    true
}

/// Collects the names of the node a JSDoc block is attached to, mirroring
/// `getNamesFromNode` from `eslint-plugin-jsdoc`.
fn names_from_node<'a>(ctx: &LintContext<'a>, node: &AstNode<'a>) -> Vec<&'a str> {
    match node.kind() {
        AstKind::VariableDeclaration(declaration) => {
            declaration.declarations.first().map_or_else(Vec::new, declarator_names)
        }
        AstKind::VariableDeclarator(declarator) => declarator_names(declarator),
        AstKind::Function(function) => binding_identifier_names(function.id.as_ref()),
        AstKind::Class(class) => binding_identifier_names(class.id.as_ref()),
        AstKind::MethodDefinition(method) => member_names(ctx, node, &method.key),
        AstKind::PropertyDefinition(property) => member_names(ctx, node, &property.key),
        AstKind::AccessorProperty(property) => member_names(ctx, node, &property.key),
        AstKind::TSPropertySignature(property) => member_names(ctx, node, &property.key),
        AstKind::TSMethodSignature(method) => member_names(ctx, node, &method.key),
        AstKind::ObjectProperty(property) => property_key_names(&property.key),
        AstKind::ObjectMethodProperty(property) => property_key_names(&property.key),
        AstKind::TSEnumDeclaration(declaration) => binding_identifier_names(Some(&declaration.id)),
        AstKind::TSEnumMember(member) => match &member.id {
            TSEnumMemberName::Identifier(identifier) => vec![identifier.name.as_str()],
            _ => Vec::new(),
        },
        AstKind::TSInterfaceDeclaration(declaration) => {
            binding_identifier_names(Some(&declaration.id))
        }
        AstKind::TSNamespaceDeclaration(declaration) => {
            binding_identifier_names(Some(&declaration.id))
        }
        AstKind::TSTypeAliasDeclaration(declaration) => {
            binding_identifier_names(Some(&declaration.id))
        }
        AstKind::ExportDeclaration(declaration) => declaration_names(&declaration.declaration),
        AstKind::ExportDefaultDeclaration(declaration) => {
            default_export_names(&declaration.declaration)
        }
        AstKind::ParenthesizedExpression(paren) => expression_names(&paren.expression),
        AstKind::Decorator(_) => names_from_node(ctx, ctx.nodes().parent_node(node.id())),
        _ => Vec::new(),
    }
}

fn declarator_names<'a>(declarator: &'a VariableDeclarator<'a>) -> Vec<&'a str> {
    let mut names = Vec::new();
    if let BindingPattern::BindingIdentifier(identifier) = &declarator.id {
        names.push(identifier.name.as_str());
    }
    if let Some(init) = &declarator.init {
        names.extend(expression_names(init));
    }
    names
}

fn expression_names<'a>(expression: &'a Expression<'a>) -> Vec<&'a str> {
    match expression.get_inner_expression() {
        Expression::Identifier(identifier) => vec![identifier.name.as_str()],
        Expression::FunctionExpression(function) => binding_identifier_names(function.id.as_ref()),
        Expression::ClassExpression(class) => binding_identifier_names(class.id.as_ref()),
        _ => Vec::new(),
    }
}

fn member_names<'a>(
    ctx: &LintContext<'a>,
    node: &AstNode<'a>,
    key: &'a PropertyKey<'a>,
) -> Vec<&'a str> {
    let nodes = ctx.nodes();
    let parent = nodes.parent_node(node.id());
    let mut names = match parent.kind() {
        AstKind::ClassBody(_) | AstKind::TSInterfaceBody(_) | AstKind::TSTypeLiteral(_) => {
            names_from_node(ctx, nodes.parent_node(parent.id()))
        }
        _ => Vec::new(),
    };
    names.extend(property_key_names(key));
    names
}

fn declaration_names<'a>(declaration: &'a Declaration<'a>) -> Vec<&'a str> {
    match declaration {
        Declaration::VariableDeclaration(declaration) => {
            declaration.declarations.first().map_or_else(Vec::new, declarator_names)
        }
        Declaration::FunctionDeclaration(function) => {
            binding_identifier_names(function.id.as_ref())
        }
        Declaration::ClassDeclaration(class) => binding_identifier_names(class.id.as_ref()),
        Declaration::TSTypeAliasDeclaration(declaration) => {
            binding_identifier_names(Some(&declaration.id))
        }
        Declaration::TSInterfaceDeclaration(declaration) => {
            binding_identifier_names(Some(&declaration.id))
        }
        Declaration::TSEnumDeclaration(declaration) => {
            binding_identifier_names(Some(&declaration.id))
        }
        Declaration::TSNamespaceDeclaration(declaration) => {
            binding_identifier_names(Some(&declaration.id))
        }
        _ => Vec::new(),
    }
}

fn default_export_names<'a>(declaration: &'a ExportDefaultDeclarationKind<'a>) -> Vec<&'a str> {
    match declaration {
        ExportDefaultDeclarationKind::FunctionDeclaration(function) => {
            binding_identifier_names(function.id.as_ref())
        }
        ExportDefaultDeclarationKind::ClassDeclaration(class) => {
            binding_identifier_names(class.id.as_ref())
        }
        ExportDefaultDeclarationKind::TSInterfaceDeclaration(declaration) => {
            binding_identifier_names(Some(&declaration.id))
        }
        _ => declaration.as_expression().map_or_else(Vec::new, expression_names),
    }
}

fn binding_identifier_names<'a>(id: Option<&'a BindingIdentifier<'a>>) -> Vec<&'a str> {
    id.map_or_else(Vec::new, |id| vec![id.name.as_str()])
}

fn property_key_names<'a>(key: &'a PropertyKey<'a>) -> Vec<&'a str> {
    match key {
        PropertyKey::StaticIdentifier(identifier) => vec![identifier.name.as_str()],
        PropertyKey::PrivateIdentifier(identifier) => vec![identifier.name.as_str()],
        PropertyKey::Identifier(identifier) => vec![identifier.name.as_str()],
        _ => Vec::new(),
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        ("/**   */\nlet myValue = 3;", None),
        ("/** count */\nlet myValue = 3;", None),
        ("/** Informative info user id. */\nlet userId: string;", None),
        (
            "/**\n * Resets all counters to zero.\n * @example\n * reset();\n */\nfunction reset () {}",
            None,
        ),
        ("let myValue,\n/** count value **/\ncount = 3;", None),
        ("/**\n * Does X Y Z work.\n */\nfunction foo() {}", None),
        ("const value = {\n/**\n * the truthiness of the prop.\n */\nprop: true,\n}", None),
        ("const value = {\n/**\n * the truthiness of the prop.\n */\n['prop']: true,\n}", None),
        ("/**\n * abc def ghi\n */\nconst abc = function def() {}", None),
        ("/**\n * name extra\n */\nclass Name {}", None),
        ("/**\n * abc name extra\n */\nconst abc = class Name {}", None),
        ("class Abc {\n/** ghi */\ndef;\n}", None),
        ("class Abc {\n/** ghi */\naccessor def;\n}", None),
        ("class Abc {\n/** ghi */\ndef() {}\n}", None),
        ("class Abc {\n/** ghi */\nabstract accessor def;\n}", None),
        ("class Abc {\n/** ghi */\nabstract def();\n}", None),
        ("class Abc {\n/** ghi */\nabstract def;\n}", None),
        ("/** abc */\nnamespace Def {}", None),
        ("class Abc {\n/** ghi */\ndef();\ndef() {}\n}", None),
        ("/** abc */\ndeclare function def();", None),
        ("/** abc */\nenum Def {}", None),
        ("enum Abc {\n/** def */\nghi,\n}", None),
        ("/** abc */\ninterface Def {}", None),
        ("/** abc */\ntype Def = {};", None),
        ("/**\n * count\n *\n * @description increment value\n */\nlet value = 3;", None),
        ("/**\n * count\n *\n * @unknownTag - increment value\n */\nlet value = 3;", None),
        ("/**\n * @other param - takes one two\n */\nfunction takesOne(param) {}", None),
        ("/**\n * takes abc param\n */\nfunction takesOne(param) {}", None),
        (
            "/**\n * @class\n *\n * @param {number} value - Some useful text\n */\nfunction MyAmazingThing(value) {}",
            None,
        ),
        (
            "/**\n * My option.\n * @default {}\n */",
            Some(serde_json::json!([{ "excludedTags": ["default"] }])),
        ),
        ("/**\n * The\n */", Some(serde_json::json!([{ "uselessWords": ["an"] }]))),
        ("/** The value. */\n\n\nlet value;", None),
        ("/** fn */\n\n// line comment\nfunction fn() {}", None),
        ("/** The foo. */ /** Does real work. */\nfunction foo() {}", None),
    ];

    let fail = vec![
        ("/** the  */\nlet myValue = 3;", None),
        ("/** The user id. */\nlet userId: string;", None),
        ("/** the my value */\nlet myValue = 3;", None),
        ("/** value **/\nlet myValue,\ncount = 3;", None),
        ("let myValue,\n/** count **/\ncount = 3;", None),
        ("/**\n * the foo.\n */\nfunction foo() {}", None),
        ("/**\n * the value foo.\n */\nconst value = function foo() {}", None),
        ("const value = {\n/**\n * the  prop.\n */\nprop: true,\n}", None),
        ("/**\n * name\n */\nclass Name {}", None),
        ("/**\n * abc def\n */\nconst abc = class Def {}", None),
        ("class Abc {\n/** the abc def! */\ndef;\n}", None),
        ("class Abc {\n/** The count. */\n#count = 0;\n}", None),
        ("interface User {\n/** The user id. */\nuserId: string;\n}", None),
        ("interface User {\n/** The user. */\nid: string;\n}", None),
        ("type User = {\n/** The user id. */\nuserId: string;\n};", None),
        ("type User = {\n/** The user. */\nid: string;\n};", None),
        ("interface Counter {\n/** Reset. */\nreset(): void;\n}", None),
        ("const _ = class Abc {\n/** the abc def! */\ndef;\n}", None),
        ("class Abc {\n/** the abc def! */\ndef() {};}", None),
        ("class Abc {\n/** def */\naccessor def;\n}", None),
        ("class Abc {\n/** def */\ndef() {}\n}", None),
        ("class Abc {\n/** def */\nabstract accessor def;\n}", None),
        ("class Abc {\n/** def */\nabstract def();\n}", None),
        ("class Abc {\n/** def */\nabstract def;\n}", None),
        ("/** abc */\nnamespace Abc {}", None),
        ("class Abc {\n/** def */\ndef();\ndef() {}\n}", None),
        ("/** abc */\ndeclare function abc();", None),
        ("/** abc */\nenum Abc {}", None),
        ("enum Abc {\n/** def */\ndef,\n}", None),
        ("/** def */\ninterface Def {}", None),
        ("/** def */\ntype Def = {};", None),
        ("/**\n * count\n *\n * @description the value\n */\nlet value = 3;", None),
        ("/** @param {number} param - the param */\nfunction takesOne(param) {}", None),
        ("/** @other param - takes one */\nfunction takesOne(param) {}", None),
        ("/**\n * takes one\n * @other param - takes one\n */\nfunction takesOne(param) {}", None),
        (
            "/**\n * - takes one\n * @other param - takes one\n */\nfunction takesOne(param) {}",
            None,
        ),
        (
            "/** A smiley/winkey. */\nlet emoji;",
            Some(serde_json::json!([{ "aliases": { "emoji": ["smiley", "winkey"] } }])),
        ),
        (
            "/**\n * package name from path\n */\nexport function packageNameFromPath(path) {\nconst base = 1;\nreturn base;\n}",
            None,
        ),
        (
            "/**\n * package name from path\n */\nexport default function packageNameFromPath(path) {\nconst base = 1;\nreturn base;\n}",
            None,
        ),
        ("/** The user id. */\nlet userId;", None),
        ("/**\n * @param {number} count - The count.\n */\nfunction increment(count) {}", None),
        (
            "/**\n * The value.\n * @param {number} value - The value.\n */\nfunction value(value) {}",
            None,
        ),
        ("/**\n * @param \"quoted name\" - quoted name\n */\nfunction quoted(opts) {}", None),
        ("/** fn */\n// line comment\nfunction fn() {}", None),
        ("/** fn */\n/* block comment */\nfunction fn() {}", None),
        ("export default /** expr */ (function expr() {});", None),
    ];

    Tester::new(InformativeDocs::NAME, InformativeDocs::PLUGIN, pass, fail).test_and_snapshot();
}
