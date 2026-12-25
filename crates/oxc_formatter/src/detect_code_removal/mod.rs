use std::collections::BTreeSet;

use rustc_hash::{FxHashMap, FxHashSet};

use oxc_allocator::Allocator;
use oxc_ast::{AstKind, ast};
use oxc_formatter_core::SourceText;
use oxc_parser::{ParseOptions, ParserReturn, Source};
use oxc_semantic::{AstNode, Semantic, SemanticBuilder};
use oxc_span::SourceType;

use crate::{
    PARSE_OPTIONS,
    formatter::{Comments, trivia::is_jsdoc_comment},
    parse_for_format,
};

pub fn detect_code_removal(
    before_text: &str,
    after_text: &str,
    source_type: SourceType,
) -> Option<String> {
    let before_stats = collect(before_text, source_type);
    let after_stats = collect(after_text, source_type);

    diff(&before_stats, &after_stats)
}

/// Collect statistics from source code.
fn collect(code: &str, source_type: SourceType) -> StatsCollector {
    // Parse the way the formatter does (so the before/after comparison matches the formatter's view).
    let allocator = Allocator::default();
    let source = Source::from_str(code, source_type, &allocator);
    let ParserReturn { program, diagnostics, .. } = parse_for_format(source);

    let mut collector = StatsCollector::default();

    // If there are parse errors, skip further analysis.
    // This will be reported in `diff()` later.
    if !diagnostics.is_empty() {
        collector.has_parse_error = true;
        return collector;
    }

    // Using semantic analysis here only to get parent node
    let semantic_ret = SemanticBuilder::new().with_build_nodes(true).build(&program);
    collector.collect(&program, &semantic_ret.semantic).collect_type_casts(&program, &allocator)
}

/// Check if there's a difference (= code removal) between before and after formatting.
fn diff(before: &StatsCollector, after: &StatsCollector) -> Option<String> {
    if before.has_parse_error {
        unreachable!("Do not expect to be called with code having parse error");
    }
    if after.has_parse_error {
        return Some("Parse error found after formatting".to_string());
    }

    // Simply compares the counts per key.
    // For a node, `debug_name()` which contains node type and its details is used as the key.
    let mut errors = Vec::new();
    let keys: BTreeSet<_> = before.counts.keys().chain(after.counts.keys()).collect();
    for key in keys {
        let before_count = before.counts.get(key).copied().unwrap_or(0);
        let after_count = after.counts.get(key).copied().unwrap_or(0);
        if before_count != after_count {
            errors.push(format!("Count mismatch for '{key}': {before_count} -> {after_count}"));
        }
    }

    (!errors.is_empty()).then_some(errors.join("\n"))
}

type Counter = FxHashMap<String, usize>;

#[derive(Debug, Default)]
struct StatsCollector {
    has_parse_error: bool,
    counts: Counter,
}

impl StatsCollector {
    #[must_use]
    fn collect<'a>(mut self, program: &ast::Program<'a>, semantic: &Semantic<'a>) -> Self {
        for comment in &program.comments {
            // By content, as two comments can become one.
            // Not in order: sorting imports moves the ones of an import with it.
            let content = comment.span.source_text(program.source_text);
            let key = if is_jsdoc_comment(comment) {
                // The `jsdoc` option rewrites it, or removes an empty one, and the options are not known here
                if content.bytes().all(|b| matches!(b, b'/' | b'*') || b.is_ascii_whitespace()) {
                    continue;
                }
                "JSDOC_COMMENT".to_string()
            } else {
                // The formatter trims the end of a line, and indents the lines of a block again
                format!("COMMENT({})", content.split_whitespace().collect::<Vec<_>>().join(" "))
            };
            self.count(key);
        }

        for node in semantic.nodes().iter() {
            self.handle_node(node, semantic);
        }

        self
    }

    /// What a type cast comment casts: the parenthesized expression behind it.
    /// The formatter's parse has no parens, so this parses again, only a file that may have a cast.
    /// e.g. `/** @type {T} */ (a).b` -> `/** @type {T} */ (a.b)`
    /// = TYPE_CAST(IdentifierReference(a)) -> TYPE_CAST(StaticMemberExpression(b))
    fn collect_type_casts(mut self, program: &ast::Program<'_>, allocator: &Allocator) -> Self {
        let source_text = SourceText::new(program.source_text);
        let comments = Comments::new(source_text, &program.comments, program.span.start, allocator);
        if !comments.has_type_cast() {
            return self;
        }

        let options = ParseOptions { preserve_parens: true, ..PARSE_OPTIONS };
        let source = Source::from_str(program.source_text, program.source_type, allocator);
        let ParserReturn { program, .. } = source.parse_with_options(options);
        let semantic = SemanticBuilder::new().with_build_nodes(true).build(&program).semantic;
        for node in semantic.nodes().iter() {
            // Not the `(` of parameters or of a head
            if let AstKind::ParenthesizedExpression(paren) = node.kind()
                && comments.is_right_behind_type_cast_comment(paren.span.start)
            {
                let target = AstKind::from_expression(paren.expression.without_parentheses());
                self.count(format!("TYPE_CAST({})", count_key(target)));
            }
        }

        self
    }

    fn count(&mut self, key: String) {
        *self.counts.entry(key).or_insert(0) += 1;
    }

    fn handle_node<'a>(&mut self, node: &AstNode<'a>, semantic: &Semantic<'a>) {
        let kind = node.kind();

        // `;` can be safely removed.
        // e.g. `;[];` -> `[];` = EmptyStatement: 1 -> 0
        if matches!(kind, AstKind::EmptyStatement(_)) {
            return;
        }

        // `TSUnionType` can have unnecessary leading `|`.
        // If there is such leading `|` with only one type, they can be removed.
        // e.g. `type T = | A` -> `type T = A` = TSUnionType: 1 -> 0
        if matches!(kind, AstKind::TSUnionType(u) if u.types.len() == 1) {
            return;
        }
        // `TSIntersectionType` can have unnecessary leading `&` too.
        // e.g. `type T = & A` -> `type T = A` = TSIntersectionType: 1 -> 0
        if matches!(kind, AstKind::TSIntersectionType(i) if i.types.len() == 1) {
            return;
        }

        // Useless parentheses can be safely removed.
        // e.g. `(a)` -> `a`
        // e.g. `type T = (A | B)` -> `type T = A | B`
        //
        // However, at the same time, some nodes are affected by parentheses removal.
        // e.g. `(a, (b, c))` -> `(a, b, c)` = SequenceExpression: 2 -> 1
        // e.g. `(a?.b)?.c` -> `a?.b?.c` = ChainExpression: 2 -> 1
        // e.g. `(a)()` -> `a()` = CallExpression(<computed>) -> CallExpression(a)
        //
        // Track of such nodes is not straightforward.
        // To detect whether only truly unnecessary parentheses were removed,
        // we need to consider semantics, scope, etc...
        //
        // NOTE: By this reason, at least for now, do not count parentheses and the affected nodes.
        // For the first place, there should be no parentheses by `preserve_parens: false`.
        if matches!(
            kind,
            AstKind::ParenthesizedExpression(_)
                | AstKind::TSParenthesizedType(_)
                | AstKind::ChainExpression(_)
                | AstKind::SequenceExpression(_)
        ) {
            return;
        }

        // Count by `debug_name` which contains the node type and its details.
        // If this is too strict, we can relax it later.
        let node_name = kind.debug_name().to_string();
        let parent_kind = semantic.nodes().parent_kind(node.id());

        // What a `/* @__PURE__ */` or a `/* @__NO_SIDE_EFFECTS__ */` applies to.
        // e.g. `(/* @__PURE__ */ a()).b()` -> `/* @__PURE__ */ a().b()` = PURE(CallExpression(a)) -> PURE(CallExpression(b))
        if match kind {
            AstKind::CallExpression(call) => call.pure,
            AstKind::NewExpression(new) => new.pure,
            AstKind::Function(function) => function.pure,
            AstKind::ArrowFunctionExpression(arrow) => arrow.pure,
            _ => false,
        } {
            self.count(format!("PURE({node_name})"));
        }

        // Object-like keys can be formatted differently based on quote options.
        // e.g. `{ "key": value }` -> `{ key: value }`
        // Therefore, we should count their value instead of their node type.
        if matches!(
            parent_kind,
            AstKind::ObjectProperty(_)
                | AstKind::ObjectMethodProperty(_)
                | AstKind::BindingProperty(_)
                | AstKind::AssignmentTargetPropertyProperty(_)
                | AstKind::MethodDefinition(_)
                | AstKind::PropertyDefinition(_)
                | AstKind::AccessorProperty(_)
                | AstKind::ImportAttribute(_)
                | AstKind::TSPropertySignature(_)
                | AstKind::TSMethodSignature(_)
                | AstKind::TSEnumMember(_)
                | AstKind::TSLiteralType(_),
        ) && matches!(
            kind,
            AstKind::IdentifierName(_) | AstKind::StringLiteral(_) | AstKind::NumericLiteral(_)
        ) {
            for prefix in ["StringLiteral(", "IdentifierName(", "NumericLiteral("] {
                if let Some(rest) = node_name.strip_prefix(prefix)
                    && let Some(value) = rest.strip_suffix(')')
                {
                    self.count(format!("OBJECT_LIKE_KEYS({value})"));
                    return;
                }
            }
        }

        // `JSXText` with only whitespace can be safely removed.
        // e.g.
        // ```text
        // return (
        //   <div>
        //     {children}
        //   </div>
        // )
        // ```
        // -> `return (<div>{children}</div>)` = JSXText(\n): 2 -> 0
        //
        // NOTE: In addition, there are many cases related to `JSXText` where whitespaces are changed.
        // Just skip counting `JSXText` with only whitespaces.
        if matches!(kind, AstKind::JSXText(t) if t.value.trim().is_empty()) {
            return;
        }

        // `JSXExpressionContainer` with a single whitespace `StringLiteral` will be removed.
        // e.g. `<div>{" "}</div>` -> `<div> </div>`
        // = JSXExpressionContainer: 1 -> 0, StringLiteral: 1 -> 0, JSXText(" "): 0 -> 1
        // e.g. `<div>{" "}{' '}</div>` -> `<div> </div>`
        // = JSXExpressionContainer: 2 -> 0, StringLiteral: 1 -> 0, JSXText(" "): 0 -> 1
        if matches!(kind, AstKind::JSXExpressionContainer(c)
            if matches!(&c.expression, ast::JSXExpression::StringLiteral(s) if s.value == " "))
        {
            // Skip `JSXExpressionContainer` containing only `StringLiteral(" ")`
            return;
        }
        if matches!(parent_kind, AstKind::JSXExpressionContainer(_))
            && matches!(kind, AstKind::StringLiteral(s) if s.value == " ")
        {
            // Skip `StringLiteral(" ")` inside `JSXExpressionContainer`
            return;
        }

        self.count(count_key(kind));
    }
}

/// `debug_name()` of `kind`, without what formatting may change.
fn count_key(kind: AstKind<'_>) -> String {
    match kind {
        // `TemplateLiteral` content may change when formatted as embedded template (html, css, etc.).
        // The number of quasis is already tracked via `TemplateElement` nodes,
        // so we only need to count `TemplateLiteral` instances without content.
        AstKind::TemplateLiteral(t) => {
            format!("TEMPLATE_LITERAL({},{})", t.quasis.len(), t.expressions.len())
        }
        // `JSXText` may contain redundant whitespaces.
        // e.g. `<p>World    </p>` -> `<p>World </p>`
        // Redundant whitespaces can be truncated even if they are inside.
        // e.g. `<p>abc   :  def</p>` -> `<p>abc : def</p>`
        AstKind::JSXText(t) if t.value != " " => {
            format!("JSX_TEXT({})", t.value.split_whitespace().collect::<Vec<_>>().join(" "))
        }
        // When ParenthesizedExpression is removed, CallExpression(calee name) may be affected.
        // e.g. `(a?.b)?.()` -> `a?.b?.()`
        // CallExpression(<computed>) -> CallExpression(b)
        AstKind::CallExpression(_) => "CALL_EXPRESSION".to_string(),
        // Tailwind sorting may reorder and/or deduplicate space-separated words in string literals.
        // Normalize by deduplicating and sorting to treat such cases as equivalent.
        // e.g. `"w-fit mx-auto"` -> `"mx-auto w-fit"` (same after normalization)
        // e.g. `"flex flex p-4"` -> `"flex p-4"` (same after normalization)
        //
        // NOTE: This normalization applies to ALL multi-word string literals,
        // which means `"hello world"` and `"world hello"` would be treated as equivalent.
        // However, the formatter does not reorder arbitrary string content,
        // and Tailwind options (custom attributes/functions) are not available here,
        // so this broad approach is acceptable for detecting code removal.
        AstKind::StringLiteral(s) if let Some(value) = s.value.as_str() => {
            let parts: Vec<_> = value.split_whitespace().collect();
            if parts.len() > 1 {
                // Deduplicate and sort
                let unique: FxHashSet<_> = parts.into_iter().collect();
                let mut sorted: Vec<_> = unique.into_iter().collect();
                sorted.sort_unstable();
                format!("SORTED_STRING({})", sorted.join(" "))
            } else {
                kind.debug_name().to_string()
            }
        }
        _ => kind.debug_name().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_code_removal() {
        for (code1, code2) in [
            ("const a = 1;", "const b = 1;"),
            ("const a = 1; // variable a", "const a = 1;"),
            ("/* block comment */ const b = 2;", "const b = 2;"),
            // Merged, or changed
            ("a; // b\n// c", "a; // b // c"),
            ("/* a */ /* a */ b", "/* a */ /* b */ b"),
            // A cast lost, or made
            ("x = /** @type {T} */ (a);", "x = /** @type {T} */ a;"),
            ("x = /** @type {T} */ a.b;", "x = /** @type {T} */ (a).b;"),
            ("x = /** @type {T} */ (a).b;", "x = /** @type {T} */ (a.b);"),
            // An annotation without its target, or with another
            ("x = /* @__PURE__ */ a();", "x = a /* @__PURE__ */();"),
            ("(/* @__PURE__ */ a()).b();", "/* @__PURE__ */ a().b();"),
        ] {
            let source_type = SourceType::default().with_typescript(true).with_jsx(true);

            let stats1 = collect(code1, source_type);
            let stats2 = collect(code2, source_type);

            assert_ne!(diff(&stats1, &stats2), None, "Expected diff not found:\n{code1}");
        }
    }

    #[test]
    fn test_no_diff_for_same_code() {
        for (code1, code2) in [
            ("const a = 1;", "const a = 1;"),
            ("for ((let.a) of foo);", "for ((let).a of foo);"),
            ("for ((let[a]) of foo);", "for ((let)[a] of foo);"),
            ("for ((let.a) in foo);", "for (let.a in foo);"),
            (r#"const { index, "0": code } = match;"#, r"const { index, 0: code } = match;"),
            (r#"({ "0": code } = match);"#, r"({ 0: code } = match);"),
            (
                r#"interface C { "assert"(condition?: boolean): void; }"#,
                r"interface C { assert(condition?: boolean): void; }",
            ),
            (
                r#"enum E { "_5" = 5, FULL_AUTO = "full_auto" }"#,
                r#"enum E { _5 = 5, FULL_AUTO = "full_auto" }"#,
            ),
            ("<div>{' '}</div>", "<div> </div>"),
            ("type T = | A;", "type T = A;"),
            ("type T = & A;", "type T = A;"),
            (r#"class A { accessor "a" = b }"#, "class A { accessor a = b }"),
            ("(a);", "a;"),
            // Trimmed, indented, rewritten by the `jsdoc` option, or moved with a sorted import
            ("// a  \nb;", "// a\nb;"),
            ("{\n/*\n  a\n*/\nb }", "{\n  /*\n    a\n  */\n  b;\n}"),
            ("/** a */ b;", "/** A. */ b;"),
            ("/** */ b;", "b;"),
            // No cast
            ("x = /** @type {T} */ a => b;", "x = /** @type {T} */ (a) => b;"),
            // The cast of what formatting changes
            (r#"clsx(/** @type {T} */ ("b a"))"#, r#"clsx(/** @type {T} */ ("a b"))"#),
            ("x = /** @type {T} */ ((a?.b)?.());", "x = /** @type {T} */ (a?.b?.());"),
            ("/* b */ import 'b'; /* a */ import 'a';", "/* a */ import 'a'; /* b */ import 'b';"),
            ("(a)();", "a();"),
            ("(a, (b, c));", "(a, b, c);"),
            ("(a?.b)?.c;", "a?.b?.c;"),
            ("(a.b)?.().c;", "a.b?.().c;"),
            ("(a?.b)?.().c", "a?.b?.().c"),
            ("for ((let)[a] in foo);", "for ((let)[a] in foo);"),
            // Tailwind CSS sorting: space-separated class names can be reordered
            (
                r#"<div className="w-fit mx-auto overscroll-contain my-24" />"#,
                r#"<div className="mx-auto my-24 w-fit overscroll-contain" />"#,
            ),
            (
                r#"<div className="container mx-auto mt-4 mb-24 overscroll-contain" />"#,
                r#"<div className="container mx-auto overscroll-contain mt-4 mb-24" />"#,
            ),
            // Function call arguments
            (r#"clsx("flex p-4 m-2")"#, r#"clsx("flex m-2 p-4")"#),
            // Duplicate class removal (preserve_duplicates: false)
            (r#"<div className="flex flex p-4" />"#, r#"<div className="flex p-4" />"#),
            // Single class should still be tracked normally
            (r#"const a = "flex";"#, r#"const a = "flex";"#),
        ] {
            let source_type = SourceType::default().with_typescript(true).with_jsx(true);

            let stats1 = collect(code1, source_type);
            let stats2 = collect(code2, source_type);

            if let Some(diff) = diff(&stats1, &stats2) {
                panic!("Unexpected diff found:\n{diff}");
            }
        }
    }
}
