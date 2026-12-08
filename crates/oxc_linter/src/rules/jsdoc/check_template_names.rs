use std::borrow::Cow;

use rustc_hash::{FxHashMap, FxHashSet};

use oxc_ast::{
    AstKind,
    ast::{
        Class, ClassType, Comment, Declaration, ExportDefaultDeclarationKind, Function,
        FunctionType, TSTypeParameterDeclaration,
    },
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::{JSDoc, JSDocTag};
use oxc_span::{GetSpan, Span};

use crate::{
    context::LintContext,
    rule::Rule,
    utils::{should_ignore_as_internal, should_ignore_as_private},
};

fn unused_template_diagnostic(tag_name: &str, name: &str, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!("@{tag_name} {name} not in use"))
        .with_help(format!("Use `{name}` in the documented type, or remove it from `@{tag_name}`."))
        .with_label(span)
}

fn blocked_tag_diagnostic(message: Cow<'_, str>, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(message.into_owned()).with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct CheckTemplateNames;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Checks that any `@template` names are actually used in the connected
    /// `@typedef`, `@callback`, `@function` or type declaration.
    ///
    /// ### Why is this bad?
    ///
    /// An unused template name documents a type parameter that the API does not
    /// have, which is misleading and usually left behind after a refactor.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// /**
    ///  * @template D
    ///  * @template V
    ///  * @typedef {[X, Y | undefined]} Pairs
    ///  */
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// /**
    ///  * @template D
    ///  * @template V
    ///  * @typedef {[D, V | undefined]} Pairs
    ///  */
    /// ```
    CheckTemplateNames,
    jsdoc,
    suspicious,
    version = "next",
    short_description = "Checks that any `@template` names are actually used in the connected `@typedef` or type alias.",
);

impl Rule for CheckTemplateNames {
    fn run_once(&self, ctx: &LintContext) {
        let settings = &ctx.settings().jsdoc;
        let template_tag_name = settings.resolve_tag_name("template");
        let blocked_message = settings.check_blocked_tag_name("template");
        // Skip parsing JSDoc blocks that cannot contain a relevant tag.
        let needle = if blocked_message.is_some() {
            Cow::Borrowed("@template")
        } else {
            Cow::Owned(format!("@{template_tag_name}"))
        };
        let comments = ctx.semantic().comments();

        let mut declarations: Option<FxHashMap<u32, AstKind<'_>>> = None;

        for (index, comment) in comments.iter().enumerate() {
            if !comment.is_jsdoc() || !ctx.source_range(comment.span).contains(needle.as_ref()) {
                continue;
            }

            let jsdoc = parse_jsdoc(comment, ctx);
            if should_ignore_as_internal(&jsdoc, settings)
                || should_ignore_as_private(&jsdoc, settings)
            {
                continue;
            }
            let tags = jsdoc.tags();

            if let Some(first_template) = tags.iter().find(|tag| tag.kind.parsed() == "template")
                && let Some(message) = &blocked_message
            {
                ctx.diagnostic(blocked_tag_diagnostic(
                    trim_default_blocked_message(message.clone()),
                    first_template.kind.span,
                ));
                continue;
            }

            if !tags.iter().any(|tag| tag.kind.parsed() == template_tag_name) {
                continue;
            }

            let mut used_names = FxHashSet::default();

            if tags.iter().any(|tag| matches!(tag.kind.parsed(), "callback" | "function")) {
                collect_params_and_returns(&jsdoc, ctx, &mut used_names);
                report_unused(&jsdoc, template_tag_name, &used_names, ctx);
                continue;
            }

            let mut typedefs = tags.iter().filter(|tag| tag.kind.parsed() == "typedef");
            if let (Some(typedef), None) = (typedefs.next(), typedefs.next()) {
                collect_tag_type(typedef, &mut used_names);
                let property_tag_name = settings.resolve_tag_name("property");
                for tag in tags.iter().filter(|tag| tag.kind.parsed() == property_tag_name) {
                    collect_tag_type(tag, &mut used_names);
                }
                report_unused(&jsdoc, template_tag_name, &used_names, ctx);
                continue;
            }

            // Only the JSDoc block nearest to a declaration describes it.
            if !is_attached_jsdoc(comments, index, ctx) {
                continue;
            }

            let declarations = declarations.get_or_insert_with(|| collect_declarations(ctx));
            let Some(kind) = declarations.get(&comment.attached_to) else {
                continue;
            };

            let checked = match kind {
                AstKind::Class(class) => check_class(class, ctx, &mut used_names),
                AstKind::Function(function) => {
                    check_function(function, &jsdoc, ctx, &mut used_names)
                }
                AstKind::TSInterfaceDeclaration(decl) => {
                    add_type_parameters(decl.type_parameters.as_deref(), &mut used_names)
                }
                AstKind::TSTypeAliasDeclaration(decl) => {
                    add_type_parameters(decl.type_parameters.as_deref(), &mut used_names)
                }
                AstKind::ExportDeclaration(export) => match &export.declaration {
                    Declaration::ClassDeclaration(class) => {
                        check_class(class, ctx, &mut used_names)
                    }
                    Declaration::FunctionDeclaration(function) => {
                        check_function(function, &jsdoc, ctx, &mut used_names)
                    }
                    Declaration::TSInterfaceDeclaration(decl) => {
                        add_type_parameters(decl.type_parameters.as_deref(), &mut used_names)
                    }
                    Declaration::TSTypeAliasDeclaration(decl) => {
                        add_type_parameters(decl.type_parameters.as_deref(), &mut used_names)
                    }
                    _ => false,
                },
                AstKind::ExportDefaultDeclaration(export) => match &export.declaration {
                    ExportDefaultDeclarationKind::ClassDeclaration(class) => {
                        check_class(class, ctx, &mut used_names)
                    }
                    ExportDefaultDeclarationKind::FunctionDeclaration(function) => {
                        check_function(function, &jsdoc, ctx, &mut used_names)
                    }
                    ExportDefaultDeclarationKind::TSInterfaceDeclaration(decl) => {
                        add_type_parameters(decl.type_parameters.as_deref(), &mut used_names)
                    }
                    _ => false,
                },
                _ => false,
            };
            if !checked {
                continue;
            }

            // Template names may be used only within the heritage clause types of a
            // class or interface, e.g. `@template T` used in `@augments {Base<T>}`.
            for tag in tags
                .iter()
                .filter(|tag| matches!(tag.kind.parsed(), "augments" | "extends" | "implements"))
            {
                collect_tag_type(tag, &mut used_names);
            }

            report_unused(&jsdoc, template_tag_name, &used_names, ctx);
        }
    }
}

/// `check_blocked_tag_name` appends a period to its default message, which the
/// `eslint-plugin-jsdoc` rule does not have.
fn trim_default_blocked_message(message: Cow<'_, str>) -> Cow<'_, str> {
    match message {
        Cow::Owned(message) => {
            Cow::Owned(message.strip_suffix('.').map(str::to_string).unwrap_or(message))
        }
        borrowed @ Cow::Borrowed(_) => borrowed,
    }
}

fn parse_jsdoc<'a>(comment: &Comment, ctx: &LintContext<'a>) -> JSDoc<'a> {
    // Skip the leading `/**` and the trailing `*/`.
    let span = Span::new(comment.span.start + 3, comment.span.end - 2);
    JSDoc::new(ctx.source_range(span), span)
}

/// Returns `true` if the comment at `index` is the JSDoc block nearest to the
/// following token, with at most one line break in between.
fn is_attached_jsdoc(comments: &[Comment], index: usize, ctx: &LintContext) -> bool {
    let comment = &comments[index];
    if !comment.is_leading() || comment.attached_to < comment.span.end {
        return false;
    }
    if comments.get(index + 1).is_some_and(|next| next.span.start < comment.attached_to) {
        return false;
    }
    let between = ctx.source_range(Span::new(comment.span.end, comment.attached_to));
    between.bytes().filter(|byte| *byte == b'\n').count() <= 1
}

/// Returns the JSDoc block attached to a node starting at `start`, if any.
fn find_attached_jsdoc<'a>(start: u32, ctx: &LintContext<'a>) -> Option<JSDoc<'a>> {
    let comments = ctx.semantic().comments();
    let index = comments.partition_point(|comment| comment.span.end <= start).checked_sub(1)?;
    let comment = &comments[index];
    (comment.is_jsdoc() && comment.attached_to == start && is_attached_jsdoc(comments, index, ctx))
        .then(|| parse_jsdoc(comment, ctx))
}

/// Collects the outermost declarations that a JSDoc block can describe, keyed
/// by their start offset.
fn collect_declarations<'a>(ctx: &LintContext<'a>) -> FxHashMap<u32, AstKind<'a>> {
    let mut declarations = FxHashMap::default();
    for node in ctx.nodes().iter() {
        let kind = node.kind();
        let is_declaration = match kind {
            AstKind::Class(class) => class.r#type == ClassType::ClassDeclaration,
            AstKind::Function(function) => function.r#type == FunctionType::FunctionDeclaration,
            AstKind::TSInterfaceDeclaration(_)
            | AstKind::TSTypeAliasDeclaration(_)
            | AstKind::ExportDeclaration(_)
            | AstKind::ExportDefaultDeclaration(_) => true,
            _ => false,
        };
        if is_declaration {
            declarations.entry(kind.span().start).or_insert(kind);
        }
    }
    declarations
}

fn add_type_parameters<'a>(
    type_parameters: Option<&TSTypeParameterDeclaration<'a>>,
    used_names: &mut FxHashSet<&'a str>,
) -> bool {
    if let Some(type_parameters) = type_parameters {
        for param in &type_parameters.params {
            used_names.insert(param.name.name.as_str());
        }
    }
    true
}

fn check_function<'a>(
    function: &Function<'a>,
    jsdoc: &JSDoc<'a>,
    ctx: &LintContext<'a>,
    used_names: &mut FxHashSet<&'a str>,
) -> bool {
    if function.r#type != FunctionType::FunctionDeclaration {
        return false;
    }
    add_type_parameters(function.type_parameters.as_deref(), used_names);
    collect_params_and_returns(jsdoc, ctx, used_names);
    true
}

fn check_class<'a>(
    class: &Class<'a>,
    ctx: &LintContext<'a>,
    used_names: &mut FxHashSet<&'a str>,
) -> bool {
    if class.r#type != ClassType::ClassDeclaration {
        return false;
    }
    add_type_parameters(class.type_parameters.as_deref(), used_names);

    let type_tag_name = ctx.settings().jsdoc.resolve_tag_name("type");
    for element in &class.body.body {
        let Some(jsdoc) = find_attached_jsdoc(element.span().start, ctx) else {
            continue;
        };
        collect_params_and_returns(&jsdoc, ctx, used_names);
        for tag in jsdoc.tags().iter().filter(|tag| tag.kind.parsed() == type_tag_name) {
            collect_tag_type(tag, used_names);
        }
    }
    true
}

fn collect_params_and_returns<'a>(
    jsdoc: &JSDoc<'a>,
    ctx: &LintContext<'a>,
    used_names: &mut FxHashSet<&'a str>,
) {
    let settings = &ctx.settings().jsdoc;
    let param_tag_name = settings.resolve_tag_name("param");
    let returns_tag_name = settings.resolve_tag_name("returns");
    for tag in jsdoc.tags() {
        let kind = tag.kind.parsed();
        if kind == param_tag_name || kind == returns_tag_name {
            collect_tag_type(tag, used_names);
        }
    }
}

fn report_unused(
    jsdoc: &JSDoc,
    template_tag_name: &str,
    used_names: &FxHashSet<&str>,
    ctx: &LintContext,
) {
    for tag in jsdoc.tags().iter().filter(|tag| tag.kind.parsed() == template_tag_name) {
        for name in parse_template_names(tag) {
            if !used_names.contains(name.as_str()) {
                ctx.diagnostic(unused_template_diagnostic(template_tag_name, &name, tag.kind.span));
            }
        }
    }
}

/// Returns the names declared by a `@template` tag, e.g. `T` and `U` for
/// `@template {string} T, U - Description`, or `T` for `@template [T=string]`.
fn parse_template_names(tag: &JSDocTag) -> Vec<String> {
    let (_, comment) = tag.type_comment();
    let body = comment.parsed();
    let body = body.trim_start();

    let names = if let Some(rest) = body.strip_prefix('[') {
        rest.find(']').map_or(rest, |end| &rest[..end])
    } else {
        let mut end = body.len();
        let mut previous = ' ';
        for (offset, character) in body.char_indices() {
            if character.is_whitespace() && previous != ',' && !previous.is_whitespace() {
                let rest = body[offset..].trim_start();
                if !rest.starts_with(',') {
                    end = offset;
                    break;
                }
            }
            if !character.is_whitespace() {
                previous = character;
            }
        }
        &body[..end]
    };

    names
        .split(',')
        .map(|name| name.split_once('=').map_or(name, |(name, _)| name).trim())
        .filter(|name| !name.is_empty())
        .map(str::to_string)
        .collect()
}

fn collect_tag_type<'a>(tag: &JSDocTag<'a>, used_names: &mut FxHashSet<&'a str>) {
    if let Some(type_part) = tag.r#type() {
        collect_type_names(type_part.parsed(), used_names);
    }
}

/// Collects the names referenced by a JSDoc type expression, e.g. `Map`,
/// `string` and `T` for `Map<string, T[]>`.
///
/// Object keys, named function parameters and member names after `.` are not
/// type references and are skipped.
fn collect_type_names<'a>(source: &'a str, used_names: &mut FxHashSet<&'a str>) {
    let bytes = source.as_bytes();
    let mut index = 0;
    // The last significant token before the current position.
    let mut previous: &str = "";

    while index < bytes.len() {
        let byte = bytes[index];
        match byte {
            b'\'' | b'"' => {
                index = skip_string(bytes, index, byte);
                previous = "string";
            }
            b'`' => {
                index = collect_template_literal(source, index, used_names);
                previous = "string";
            }
            _ if byte.is_ascii_whitespace() => index += 1,
            _ if is_identifier_start(source, index) => {
                let start = index;
                while index < bytes.len() && is_identifier_part(source, index) {
                    index += source[index..].chars().next().map_or(1, char::len_utf8);
                }
                let name = &source[start..index];
                let is_member = matches!(previous, "." | "#" | "~");
                let is_key =
                    matches!(previous, "" | "{" | "(" | "[" | "," | ";" | "..." | "readonly")
                        && next_is_key_separator(&source[index..]);
                if !is_member && !is_key {
                    used_names.insert(name);
                }
                previous = if name == "readonly" { "readonly" } else { "name" };
            }
            b'.' if source[index..].starts_with("...") => {
                index += 3;
                previous = "...";
            }
            _ => {
                let len = source[index..].chars().next().map_or(1, char::len_utf8);
                previous = &source[index..index + len];
                index += len;
            }
        }
    }
}

fn is_identifier_start(source: &str, index: usize) -> bool {
    source[index..].chars().next().is_some_and(|c| c == '_' || c == '$' || c.is_alphabetic())
}

fn is_identifier_part(source: &str, index: usize) -> bool {
    source[index..].chars().next().is_some_and(|c| c == '_' || c == '$' || c.is_alphanumeric())
}

fn next_is_key_separator(rest: &str) -> bool {
    let rest = rest.trim_start();
    let rest = rest.strip_prefix('?').map_or(rest, str::trim_start);
    rest.starts_with(':') && !rest.starts_with("::")
}

/// Returns the index just past the closing quote of the string starting at `start`.
fn skip_string(bytes: &[u8], start: usize, quote: u8) -> usize {
    let mut index = start + 1;
    while index < bytes.len() {
        match bytes[index] {
            b'\\' => index += 2,
            byte if byte == quote => return index + 1,
            _ => index += 1,
        }
    }
    bytes.len()
}

/// Collects names from the `${...}` placeholders of a template literal type and
/// returns the index just past its closing backtick.
fn collect_template_literal<'a>(
    source: &'a str,
    start: usize,
    used_names: &mut FxHashSet<&'a str>,
) -> usize {
    let bytes = source.as_bytes();
    let mut index = start + 1;
    while index < bytes.len() {
        match bytes[index] {
            b'\\' => index += 2,
            b'`' => return index + 1,
            b'$' if bytes.get(index + 1) == Some(&b'{') => {
                let inner_start = index + 2;
                let mut depth = 1;
                let mut inner_end = inner_start;
                while inner_end < bytes.len() {
                    match bytes[inner_end] {
                        b'{' => depth += 1,
                        b'}' => {
                            depth -= 1;
                            if depth == 0 {
                                break;
                            }
                        }
                        _ => {}
                    }
                    inner_end += 1;
                }
                collect_type_names(&source[inner_start..inner_end], used_names);
                index = inner_end + 1;
            }
            _ => index += 1,
        }
    }
    bytes.len()
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        (
            r"
        /**
         * @template D
         * @template V
         */
        export type Pairs<D, V> = [D, V | undefined];
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template D
         * @template V
         * @typedef {[D, V | undefined]} Pairs
         */
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template D, U, V
         */
        export type Extras<D, U, V> = [D, U, V | undefined];
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template D, U, V
         * @typedef {[D, U, V | undefined]} Extras
         */
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template X
         * @typedef {[D, U, V | undefined]} Extras
         * @typedef {[D, U, V | undefined]} Extras
         */
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @typedef Foo
         * @prop {string} bar
         */
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template D
         * @template V
         * @typedef Pairs
         * @property {D} foo
         * @property {V} bar
         */
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template Type
         */
        interface GenericIdentityFn<Type> {
          (arg: Type): Type;
        }
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template Type
         */
        export interface GenericIdentityFn<Type> {
          (arg: Type): Type;
        }
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template Type
         */
        export default interface GenericIdentityFn<Type> {
          (arg: Type): Type;
        }
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template Type
         */
        function identity<Type>(arg: Type): Type {
          return arg;
        }
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template Type
         */
        export function identity<Type>(arg: Type): Type {
          return arg;
        }
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template Type
         */
        export default function identity<Type>(arg: Type): Type {
          return arg;
        }
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template NumType
         */
        class GenericNumber<NumType> {
          zeroValue: NumType;
          add: (x: NumType, y: NumType) => NumType;
        }
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template NumType
         */
        export class GenericNumber<NumType> {
          zeroValue: NumType;
          add: (x: NumType, y: NumType) => NumType;
        }
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template NumType
         */
        export default class GenericNumber<NumType> {
          zeroValue: NumType;
          add: (x: NumType, y: NumType) => NumType;
        }
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template NumType
         */
        export default class <NumType> {
          zeroValue: NumType;
          add: (x: NumType, y: NumType) => NumType;
        }
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * Uses the provided callback to group the given array into the keys of a map.
         * Based on the array grouping proposal: https://github.com/tc39/proposal-array-grouping/
         *
         * @template T
         * @param {T[]} array
         * @param {(value: T, index: number) => string} callbackFn
         * @returns {Map<string, T[]>}
         */
        export function mapGroupBy(array, callbackFn) {
        }
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template D
         * @template V
         * @callback
         * @returns {[D, V | undefined]}
         */
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template D
         * @template V
         * @function
         * @returns {[D, V | undefined]}
         */
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template D
         * @template V
         * @function
         * @param {[D, V | undefined]} someParam
         */
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template {string} U
         */
        export class User {
          /**
           * @type {U}
           */
          name;
        }
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template {string} U
         */
        export class User {
          /**
           * @param {U} name
           */
          constructor(name) {
            this.name = name;
          }
          methodToIgnore() {}
        }
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template [ChannelDataType=undefined]
         * @param {string} messageType - A key used for sending and receiving messages.
         * @returns {MessageChannel<ChannelDataType>} A channel that can create messages of its
         * own type.
         */
        export function createMessageChannel(messageType) {
          // Note: It should also infer the type if the new channel is returned
          // directly rather than returned as a typed variable.

          /** @type {MessageChannel<ChannelDataType>} */
          const messageChannel = new MessageChannel(messageType);

          return messageChannel;
        }
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template T
         * @augments {Set<T>}
         */
        export class MySet extends Set {}
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template U
         * @extends {Set<U>}
         */
        export class MySet extends Set {}
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template T
         * @implements {Iterable<T>}
         */
        export class MyIterable {}
      ",
            None,
            None,
        ),
        // Additional cases, checked against eslint-plugin-jsdoc v65.0.1.
        (
            r"/**
 * @template T
 * @typedef {{ key: T }} Wrapper
 */",
            None,
            None,
        ),
        (
            r"/**
 * @template T
 * @callback Mapper
 * @param {(value: T) => string} fn
 */",
            None,
            None,
        ),
        (
            r"/**
 * @template T, U
 * @typedef {T extends string ? U : never} Pick
 */",
            None,
            None,
        ),
        (
            r"/**
 * @template T
 * @typedef {`prefix-${T}`} Prefixed
 */",
            None,
            None,
        ),
        (
            r"/**
 * @template T
 */

function foo() {}",
            None,
            None,
        ),
        (
            r"/**
 * @tpl T
 * @typedef {T[]} List
 */",
            None,
            Some(
                serde_json::json!({ "settings": {"jsdoc":{"tagNamePreference":{"template":"tpl"}}} }),
            ),
        ),
        (
            r"/**
 * @private
 * @template T
 * @typedef {string} Hidden
 */",
            None,
            Some(serde_json::json!({ "settings": {"jsdoc":{"ignorePrivate":true}} })),
        ),
        (
            r"/**
 * @access private
 * @template T
 * @typedef {string} Hidden
 */",
            None,
            Some(serde_json::json!({ "settings": {"jsdoc":{"ignorePrivate":true}} })),
        ),
        (
            r"/**
 * @internal
 * @template T
 * @typedef {string} Hidden
 */",
            None,
            Some(serde_json::json!({ "settings": {"jsdoc":{"ignoreInternal":true}} })),
        ),
    ];

    let fail = vec![
        (
            r"
        /**
         * @template D
         * @template V
         */
        type Pairs<X, Y> = [X, Y | undefined];
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template D
         * @template V
         */
        export type Pairs<X, Y> = [X, Y | undefined];
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template D
         * @template V
         * @typedef {[X, Y | undefined]} Pairs
         */
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template D
         * @template V
         */
        export type Pairs = [number, undefined];
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template D
         * @template V
         * @typedef {[undefined]} Pairs
         */
      ",
            None,
            Some(serde_json::json!({ "settings": {"jsdoc":{"mode":"permissive"}} })),
        ),
        (
            r"
        /**
         * @template D, U, V
         */
        export type Extras<D, U> = [D, U | undefined];
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template D, U, V
         * @typedef {[D, U | undefined]} Extras
         */
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template D
         * @template V
         * @typedef Pairs
         * @property {V} foo
         */
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template D
         * @template V
         */
        interface GenericIdentityFn<Type> {
          (arg: Type): Type;
        }
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template D
         * @template V
         */
        export interface GenericIdentityFn<Type> {
          (arg: Type): Type;
        }
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template D
         * @template V
         */
        export default interface GenericIdentityFn<Type> {
          (arg: Type): Type;
        }
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template D
         * @template V
         */
        function identity<Type>(arg: Type): Type {
          return arg;
        }
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template D
         * @template V
         */
        export function identity<Type>(arg: Type): Type {
          return arg;
        }
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template D
         * @template V
         */
        export default function identity<Type>(arg: Type): Type {
          return arg;
        }
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template D
         * @template V
         */
        class GenericNumber<NumType> {
          zeroValue: NumType;
          add: (x: NumType, y: NumType) => NumType;
        }
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template D
         * @template V
         */
        export class GenericNumber<NumType> {
          zeroValue: NumType;
          add: (x: NumType, y: NumType) => NumType;
        }
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template D
         * @template V
         */
        export default class GenericNumber<NumType> {
          zeroValue: NumType;
          add: (x: NumType, y: NumType) => NumType;
        }
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template D
         * @template V
         */
        export default class <NumType> {
          zeroValue: NumType;
          add: (x: NumType, y: NumType) => NumType;
        }
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template D
         * @template V
         * @callback
         * @returns {[X, Y | undefined]}
         */
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template D
         * @template V
         * @function
         * @returns {[X, Y | undefined]}
         */
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template D
         * @template V
         * @function
         * @param {[X, Y | undefined]} someParam
         */
      ",
            None,
            None,
        ),
        (
            r"
        /**
         * @template
         */
      ",
            None,
            Some(
                serde_json::json!({ "settings": {"jsdoc":{"tagNamePreference":{"template":false}}} }),
            ),
        ),
        // Additional cases, checked against eslint-plugin-jsdoc v65.0.1.
        (
            r"/**
 * @template key
 * @typedef {{ key: string }} Wrapper
 */",
            None,
            None,
        ),
        (
            r"/**
 * @template value
 * @callback Mapper
 * @param {(value: string) => string} fn
 */",
            None,
            None,
        ),
        (
            r"/**
 * @template T
 * @typedef {Foo.T} Member
 */",
            None,
            None,
        ),
        (
            r"/**
 * @template T
 */
function foo() {}",
            None,
            None,
        ),
        (
            r"/**
 * @tpl T
 * @typedef {string} Name
 */",
            None,
            Some(
                serde_json::json!({ "settings": {"jsdoc":{"tagNamePreference":{"template":"tpl"}}} }),
            ),
        ),
        (
            r"/**
 * @private
 * @internal
 * @template T
 * @typedef {string} Hidden
 */",
            None,
            None,
        ),
    ];

    Tester::new(CheckTemplateNames::NAME, CheckTemplateNames::PLUGIN, pass, fail)
        .test_and_snapshot();
}
