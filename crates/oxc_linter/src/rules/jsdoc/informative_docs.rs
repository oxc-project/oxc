use std::borrow::Cow;

use cow_utils::CowUtils;

use rustc_hash::{FxHashMap, FxHashSet};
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

// The config is boxed to keep `RuleEnum` small (see `size_asserts`).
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

        // Maps a JSDoc block to the names of the node it documents.
        let mut names_by_jsdoc: FxHashMap<u32, String> = FxHashMap::default();
        for node in ctx.nodes().iter() {
            if !matches!(
                node.kind(),
                AstKind::VariableDeclaration(_)
                    | AstKind::VariableDeclarator(_)
                    | AstKind::Function(_)
                    | AstKind::Class(_)
                    | AstKind::MethodDefinition(_)
                    | AstKind::PropertyDefinition(_)
                    | AstKind::AccessorProperty(_)
                    | AstKind::ObjectProperty(_)
                    | AstKind::ObjectMethodProperty(_)
                    | AstKind::TSEnumDeclaration(_)
                    | AstKind::TSEnumMember(_)
                    | AstKind::TSInterfaceDeclaration(_)
                    | AstKind::TSNamespaceDeclaration(_)
                    | AstKind::TSTypeAliasDeclaration(_)
                    | AstKind::ExportDeclaration(_)
                    | AstKind::ExportDefaultDeclaration(_)
                    | AstKind::Decorator(_)
            ) {
                continue;
            }

            let Some(jsdocs) = ctx.jsdoc().get_all_by_node(ctx.nodes(), node) else {
                continue;
            };

            // Upstream only considers a block attached to the documented node when at most
            // `maxLines` (default `1`) line breaks separate them; blocks that are farther
            // away are checked without a documented name.
            let node_start = node.kind().span().start;
            if jsdocs.iter().all(|jsdoc| {
                !is_within_max_lines(source_text, jsdoc.comment_span().end, node_start)
            }) {
                continue;
            }

            let names = names_from_node(ctx, node);
            if names.is_empty() {
                continue;
            }

            let names_text = names.join(" ");
            for jsdoc in jsdocs {
                if is_within_max_lines(source_text, jsdoc.comment_span().end, node_start) {
                    names_by_jsdoc.entry(jsdoc.span.start).or_insert_with(|| names_text.clone());
                }
            }
        }

        for jsdoc in ctx
            .jsdoc()
            .iter_all()
            .filter(|jsdoc| !should_ignore_as_internal(jsdoc, settings))
            .filter(|jsdoc| !should_ignore_as_private(jsdoc, settings))
        {
            let Some(names) = names_by_jsdoc.get(&jsdoc.span.start) else {
                // A block without a documented node is still checked, with no names.
                self.check_jsdoc(ctx, jsdoc, "");
                continue;
            };
            self.check_jsdoc(ctx, jsdoc, names);
        }
    }
}

impl InformativeDocs {
    fn check_jsdoc(&self, ctx: &LintContext, jsdoc: &JSDoc, names: &str) {
        let source_text = ctx.source_text();

        for tag in jsdoc.tags() {
            let tag_name = tag.kind.parsed();
            if self.0.excluded_tags.iter().any(|excluded| excluded == tag_name) {
                continue;
            }

            let (name_part, comment_part) = tag_description_and_name(tag);
            let tag_names = match name_part {
                Some(name) if !names.is_empty() => Cow::Owned(format!("{name} {names}")),
                Some(name) => Cow::Borrowed(name),
                None => Cow::Borrowed(names),
            };

            let description = comment_part;
            if !description.is_empty() && !self.is_informative(&description, &tag_names) {
                // Reported at the start of the tag's line, like upstream.
                let line_start = line_start_offset(source_text, tag.span.start);
                ctx.diagnostic(uninformative_tag_description_diagnostic(Span::empty(line_start)));
            }
        }

        // The block description is reported at the start of the JSDoc block.
        let description = jsdoc.comment().parsed();
        if !description.is_empty() && !self.is_informative(&description, names) {
            ctx.diagnostic(uninformative_description_diagnostic(jsdoc.comment_span()));
        }
    }

    /// Checks whether `description` introduces at least one word that is not part of
    /// `names`, an alias of one of those words, or a useless word.
    ///
    /// Mirrors `are-docs-informative`: words are split on any character other than
    /// letters, numbers and `_`, and on `camelCase` boundaries, then compared
    /// case-insensitively.
    fn is_informative(&self, description: &str, names: &str) -> bool {
        let mut words: FxHashSet<String> = self.split_into_words(description).into_iter().collect();
        for name_word in self.split_into_words(names) {
            words.remove(&name_word);
        }
        for useless_word in &self.0.useless_words {
            words.remove(useless_word);
        }
        !words.is_empty()
    }

    fn split_into_words(&self, text: &str) -> Vec<String> {
        let mut words = Vec::new();
        let mut current = String::new();
        let mut chars = text.chars().peekable();
        while let Some(c) = chars.next() {
            if !c.is_alphanumeric() && c != '_' {
                push_word(&mut current, &self.0.aliases, &mut words);
                continue;
            }
            if c.is_lowercase() && chars.peek().is_some_and(|next| next.is_uppercase()) {
                // `camelCase` boundary
                current.push(c);
                push_word(&mut current, &self.0.aliases, &mut words);
                continue;
            }
            current.push(c);
        }
        push_word(&mut current, &self.0.aliases, &mut words);
        words
    }
}

fn push_word(
    current: &mut String,
    aliases: &FxHashMap<String, Vec<String>>,
    words: &mut Vec<String>,
) {
    if current.is_empty() {
        return;
    }
    let lowercased = current.cow_to_lowercase();
    match aliases.get(lowercased.as_ref()) {
        // An aliased word stands in for each of its synonyms.
        Some(aliases) => words.extend(aliases.iter().cloned()),
        None => words.push(lowercased.into_owned()),
    }
    current.clear();
}

/// Splits a JSDoc tag into its optional name and its description.
///
/// Mirrors `@es-joy/jsdoccomment`'s `parseComment`: some tags are parsed without a
/// name (`defaultNoNames`), with their body (minus a leading `{type}` for typed
/// ones) being the whole description.
fn tag_description_and_name<'a>(tag: &JSDocTag<'a>) -> (Option<&'a str>, String) {
    let kind = tag.kind.parsed();

    // `see` with an inline `{@link}` tag is parsed without a name or a type.
    let nameless_untyped = kind == "see" && tag.comment().parsed().contains("{@link")
        || matches!(
            kind,
            "default"
                | "defaultvalue"
                | "description"
                | "example"
                | "file"
                | "fileoverview"
                | "license"
                | "overview"
                | "summary"
        );
    if nameless_untyped {
        return (None, tag.comment().parsed());
    }
    if matches!(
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
    ) {
        let (_, comment_part) = tag.type_comment();
        return (None, comment_part.parsed());
    }

    let (_, name_part, comment_part) = tag.type_name_comment();
    (name_part.map(|name| name.parsed()), comment_part.parsed())
}

/// Whether at most one line break (upstream's default `maxLines`) separates the JSDoc
/// block from the node it documents.
fn is_within_max_lines(source_text: &str, comment_end: u32, node_start: u32) -> bool {
    source_text[comment_end as usize..node_start as usize]
        .bytes()
        .filter(|byte| *byte == b'\n')
        .count()
        <= 1
}

fn line_start_offset(source_text: &str, position: u32) -> u32 {
    let prefix = &source_text[..position as usize];
    match prefix.rfind('\n') {
        Some(index) => u32::try_from(index + 1).unwrap_or_default(),
        None => 0,
    }
}

/// Collects the names of the node a JSDoc block is attached to, mirroring
/// `getNamesFromNode` from `eslint-plugin-jsdoc`.
fn names_from_node<'a>(ctx: &LintContext<'a>, node: &AstNode<'a>) -> Vec<Cow<'a, str>> {
    match node.kind() {
        // Variables are documented by the first declarator's name and its initializer's name.
        AstKind::VariableDeclaration(declaration) => {
            declaration.declarations.first().map_or_else(Vec::new, declarator_names)
        }
        AstKind::VariableDeclarator(declarator) => declarator_names(declarator),
        AstKind::Function(function) => binding_identifier_names(function.id.as_ref()),
        AstKind::Class(class) => binding_identifier_names(class.id.as_ref()),
        // Class members are documented by the class name plus the member key.
        AstKind::MethodDefinition(method) => class_member_names(ctx, node, &method.key),
        AstKind::PropertyDefinition(property) => class_member_names(ctx, node, &property.key),
        AstKind::AccessorProperty(property) => class_member_names(ctx, node, &property.key),
        // Object properties are documented by their key.
        AstKind::ObjectProperty(property) => property_key_names(&property.key),
        AstKind::ObjectMethodProperty(property) => property_key_names(&property.key),
        AstKind::TSEnumDeclaration(declaration) => binding_identifier_names(Some(&declaration.id)),
        AstKind::TSEnumMember(member) => match &member.id {
            TSEnumMemberName::Identifier(identifier) => {
                vec![Cow::Borrowed(identifier.name.as_str())]
            }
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
        // `export` / `export default` declarations are documented by the exported name.
        AstKind::ExportDeclaration(declaration) => declaration_names(&declaration.declaration),
        AstKind::ExportDefaultDeclaration(declaration) => {
            default_export_names(&declaration.declaration)
        }
        // A JSDoc block before a decorator documents the decorated node.
        AstKind::Decorator(_) => names_from_node(ctx, ctx.nodes().parent_node(node.id())),
        _ => Vec::new(),
    }
}

fn declarator_names<'a>(declarator: &'a VariableDeclarator<'a>) -> Vec<Cow<'a, str>> {
    let mut names = Vec::new();
    if let BindingPattern::BindingIdentifier(identifier) = &declarator.id {
        names.push(Cow::Borrowed(identifier.name.as_str()));
    }
    if let Some(init) = &declarator.init {
        match init {
            Expression::Identifier(identifier) => {
                names.push(Cow::Borrowed(identifier.name.as_str()));
            }
            Expression::FunctionExpression(function) => {
                names.extend(binding_identifier_names(function.id.as_ref()));
            }
            Expression::ClassExpression(class) => {
                names.extend(binding_identifier_names(class.id.as_ref()));
            }
            _ => {}
        }
    }
    names
}

fn class_member_names<'a>(
    ctx: &LintContext<'a>,
    node: &AstNode<'a>,
    key: &'a PropertyKey<'a>,
) -> Vec<Cow<'a, str>> {
    // Upstream uses the enclosing class' name: `node.parent.parent`.
    let mut names = Vec::new();
    let nodes = ctx.nodes();
    let parent = nodes.parent_node(node.id());
    if matches!(parent.kind(), AstKind::ClassBody(_))
        && let AstKind::Class(class) = nodes.parent_node(parent.id()).kind()
        && let Some(id) = class.id.as_ref()
    {
        names.push(Cow::Borrowed(id.name.as_str()));
    }
    names.extend(property_key_names(key));
    names
}

fn declaration_names<'a>(declaration: &'a Declaration<'a>) -> Vec<Cow<'a, str>> {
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

fn default_export_names<'a>(
    declaration: &'a ExportDefaultDeclarationKind<'a>,
) -> Vec<Cow<'a, str>> {
    match declaration {
        ExportDefaultDeclarationKind::FunctionDeclaration(function)
        | ExportDefaultDeclarationKind::FunctionExpression(function) => {
            binding_identifier_names(function.id.as_ref())
        }
        ExportDefaultDeclarationKind::ClassDeclaration(class)
        | ExportDefaultDeclarationKind::ClassExpression(class) => {
            binding_identifier_names(class.id.as_ref())
        }
        ExportDefaultDeclarationKind::TSInterfaceDeclaration(declaration) => {
            binding_identifier_names(Some(&declaration.id))
        }
        ExportDefaultDeclarationKind::Identifier(identifier) => {
            vec![Cow::Borrowed(identifier.name.as_str())]
        }
        _ => Vec::new(),
    }
}

fn binding_identifier_names<'a>(id: Option<&'a BindingIdentifier<'a>>) -> Vec<Cow<'a, str>> {
    id.map_or_else(Vec::new, |id| vec![Cow::Borrowed(id.name.as_str())])
}

fn property_key_names<'a>(key: &'a PropertyKey<'a>) -> Vec<Cow<'a, str>> {
    match key {
        PropertyKey::StaticIdentifier(identifier) => {
            vec![Cow::Borrowed(identifier.name.as_str())]
        }
        // Computed keys like `{ [computed]: 1 }` are identifiers upstream counts.
        PropertyKey::Identifier(identifier) => vec![Cow::Borrowed(identifier.name.as_str())],
        _ => Vec::new(),
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        ("/**   */\nlet myValue = 3;", None),
        ("/** count */\nlet myValue = 3;", None),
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
        // A JSDoc block separated from the node by more than `maxLines` (default `1`)
        // line breaks is checked without a documented name.
        ("/** The value. */\n\n\nlet value;", None),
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
        // From the linked issue.
        ("/** The user id. */\nlet userId;", None),
        ("/**\n * @param {number} count - The count.\n */\nfunction increment(count) {}", None),
        (
            "/**\n * The value.\n * @param {number} value - The value.\n */\nfunction value(value) {}",
            None,
        ),
    ];

    Tester::new(InformativeDocs::NAME, InformativeDocs::PLUGIN, pass, fail).test_and_snapshot();
}
