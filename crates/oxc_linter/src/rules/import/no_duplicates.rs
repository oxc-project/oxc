use std::borrow::Cow;

use itertools::Itertools;
use rustc_hash::{FxHashMap, FxHashSet};
use schemars::JsonSchema;
use serde::Deserialize;

use oxc_ast::{
    AstKind,
    ast::{ImportDeclaration, ImportDeclarationSpecifier},
};
use oxc_diagnostics::{LabeledSpan, OxcDiagnostic};
use oxc_macros::declare_oxc_lint;
use oxc_span::Span;
use oxc_syntax::line_terminator::is_line_terminator;

use crate::{
    context::LintContext,
    fixer::{RuleFix, RuleFixer},
    module_record::{ImportImportName, RequestedModule},
    rule::{DefaultRuleConfig, Rule},
};

fn no_duplicates_diagnostic<I>(
    module_name: &str,
    first_import: Span,
    other_imports: I,
) -> OxcDiagnostic
where
    I: IntoIterator<Item = Span>,
{
    const MAX_MODULE_LEN: usize = 16;

    let message = if module_name.len() > MAX_MODULE_LEN {
        Cow::Borrowed("Modules should not be imported multiple times in the same file")
    } else {
        Cow::Owned(format!("Module '{module_name}' is imported more than once in this file"))
    };
    let labels = std::iter::once(first_import.primary_label("It is first imported here"))
        .chain(other_imports.into_iter().map(LabeledSpan::underline));

    OxcDiagnostic::warn(message)
        .with_labels(labels)
        .with_help("Merge these imports into a single import statement")
}

// <https://github.com/import-js/eslint-plugin-import/blob/v2.29.1/docs/rules/no-duplicates.md>
#[derive(Debug, Default, Clone, JsonSchema, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct NoDuplicates {
    /// When set to `true`, prefer inline type imports instead of separate type import
    /// statements for TypeScript code.
    ///
    /// Examples of **correct** code with this option set to `true`:
    /// ```typescript
    /// import { Foo, type Bar } from './module';
    /// ```
    #[serde(alias = "prefer-inline")]
    prefer_inline: bool,

    /// When set to `true`, the rule will consider the query string part of the import path
    /// when determining if imports are duplicates. This is useful when using loaders like
    /// webpack that use query strings to configure how a module should be loaded.
    ///
    /// Examples of **correct** code with this option set to `true`:
    /// ```javascript
    /// import x from './bar?optionX';
    /// import y from './bar?optionY';
    /// ```
    consider_query_string: bool,
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Reports if a resolved path is imported more than once in the same module.
    /// Imports with different import attributes are treated as distinct modules.
    /// This helps avoid unnecessary duplicate imports and keeps the code clean.
    ///
    /// ### Why is this bad?
    ///
    /// Importing the same module multiple times can lead to redundancy and
    /// unnecessary complexity. It also affects maintainability, as it might
    /// confuse developers and result in inconsistent usage of imports across the code.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// import { foo } from './module';
    /// import { bar } from './module';
    ///
    /// import a from './module';
    /// import { b } from './module';
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```typescript
    /// import { foo, bar } from './module';
    ///
    /// import * as a from 'foo'; // separate statements for namespace imports
    /// import { b } from 'foo';
    ///
    /// import { c } from 'foo';      // separate type imports, unless
    /// import type { d } from 'foo'; // `prefer-inline` is true
    /// ```
    NoDuplicates,
    import,
    style,
    recommended,
    conditional_fix,
    config = NoDuplicates,
    version = "0.2.11",
    short_description = "Forbid importing the same module multiple times.",
);

impl Rule for NoDuplicates {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run_once<'a>(&self, ctx: &LintContext<'a>) {
        let module_record = ctx.module_record();

        let mut import_declarations: Option<FxHashMap<Span, &'a ImportDeclaration<'a>>> = None;

        let groups = module_record
            .requested_modules
            .iter()
            .map(|(source, requested_modules)| {
                let resolved_absolute_path = module_record.get_loaded_module(source).map_or_else(
                    || source.to_string(),
                    |module| module.resolved_absolute_path.to_string_lossy().to_string(),
                );
                // When consider_query_string is true, include the query string in the grouping key.
                // When false (default), strip query strings so imports with different query strings
                // are grouped together as duplicates.
                let grouping_key = if self.consider_query_string {
                    // Include query string from the original source
                    if let Some(query_pos) = source.as_str().find('?') {
                        format!("{}{}", resolved_absolute_path, &source.as_str()[query_pos..])
                    } else {
                        resolved_absolute_path
                    }
                } else {
                    resolved_absolute_path
                };
                (grouping_key, requested_modules)
            })
            .chunk_by(|r| r.0.clone());

        for (_path, group) in &groups {
            let requested_modules = group
                .into_iter()
                .flat_map(|(_path, requested_modules)| requested_modules)
                .filter(|requested_module| requested_module.is_import);
            let requested_modules = requested_modules.collect::<Vec<_>>();
            if requested_modules.len() <= 1 {
                continue;
            }

            let declarations =
                import_declarations.get_or_insert_with(|| build_import_declarations(ctx));
            // Attribute order and key spelling do not affect module identity. An empty
            // clause is equivalent to having no attributes.
            let mut attribute_groups = FxHashMap::<_, Vec<_>>::default();
            for module in requested_modules {
                let mut attributes = declarations
                    .get(&module.statement_span)
                    .and_then(|decl| decl.with_clause.as_ref())
                    .into_iter()
                    .flat_map(|clause| &clause.with_entries)
                    // The canonical bytes identify the value and give a stable order.
                    .map(|attribute| {
                        (attribute.key.as_js_str().as_bytes(), attribute.value.value.as_bytes())
                    })
                    .collect::<Vec<_>>();
                attributes.sort_unstable();
                attribute_groups.entry(attributes).or_default().push(module);
            }

            for (_, requested_modules) in
                attribute_groups.into_iter().sorted_by(|(a, _), (b, _)| a.cmp(b))
            {
                let mut groups = ImportGroups::default();
                // Side-effect and top-level type-only imports cannot be merged directly. A runtime
                // import with specifiers (including inline type specifiers) can absorb either.
                let mut side_effect_imports = Vec::new();
                let mut type_only_imports = Vec::new();
                let mut has_runtime_specifiers = false;
                for requested_module in requested_modules {
                    let mut import_entries = module_record
                        .import_entries
                        .iter()
                        .filter(|entry| entry.module_request.span == requested_module.span)
                        .peekable();
                    if import_entries.peek().is_none() {
                        if requested_module.is_type && !self.prefer_inline {
                            groups.named_types.push(requested_module);
                        } else {
                            groups.values.push(requested_module);
                            if requested_module.is_type {
                                type_only_imports.push(requested_module);
                            } else {
                                side_effect_imports.push(requested_module);
                            }
                        }
                        continue;
                    }

                    for entry in import_entries {
                        let group = match (&entry.import_name, entry.is_type) {
                            (ImportImportName::NamespaceObject, true) => {
                                &mut groups.namespace_types
                            }
                            (ImportImportName::NamespaceObject, false) => &mut groups.namespaces,
                            (ImportImportName::Name(_), true) if !self.prefer_inline => {
                                &mut groups.named_types
                            }
                            (ImportImportName::Default(_) | ImportImportName::Source(_), true) => {
                                &mut groups.default_types
                            }
                            _ => &mut groups.values,
                        };
                        if group.last() != Some(&requested_module) {
                            group.push(requested_module);
                        }
                    }
                    if groups.values.last() == Some(&requested_module) {
                        if requested_module.is_type {
                            type_only_imports.push(requested_module);
                        } else {
                            has_runtime_specifiers = true;
                        }
                    }
                }

                let mut check = |group: &[&RequestedModule]| {
                    check_duplicates(ctx, &mut import_declarations, self.prefer_inline, group);
                };
                if has_runtime_specifiers {
                    check(&groups.values);
                } else {
                    check(&side_effect_imports);
                    check(&type_only_imports);
                }
                check(&groups.named_types);
                check(&groups.namespaces);
                check(&groups.default_types);
                check(&groups.namespace_types);
            }
        }
    }
}

#[derive(Default)]
struct ImportGroups<'a> {
    values: Vec<&'a RequestedModule>,
    named_types: Vec<&'a RequestedModule>,
    namespaces: Vec<&'a RequestedModule>,
    default_types: Vec<&'a RequestedModule>,
    namespace_types: Vec<&'a RequestedModule>,
}

fn build_import_declarations<'a>(
    ctx: &LintContext<'a>,
) -> FxHashMap<Span, &'a ImportDeclaration<'a>> {
    ctx.nodes()
        .iter()
        .filter_map(|node| match node.kind() {
            AstKind::ImportDeclaration(decl) => Some((decl.span, decl)),
            _ => None,
        })
        .collect()
}

fn check_duplicates<'a>(
    ctx: &LintContext<'a>,
    import_declarations: &mut Option<FxHashMap<Span, &'a ImportDeclaration<'a>>>,
    prefer_inline: bool,
    requested_modules: &[&RequestedModule],
) {
    if requested_modules.len() <= 1 {
        return;
    }

    let mut labels = requested_modules.iter().map(|m| m.span);
    let first = labels.next().unwrap(); // we know there is at least one
    let module_name = ctx.source_range(first).trim_matches('\'').trim_matches('"');
    let diagnostic = no_duplicates_diagnostic(module_name, first, labels);

    let import_declarations =
        import_declarations.get_or_insert_with(|| build_import_declarations(ctx));
    let decls: Vec<&ImportDeclaration<'a>> = requested_modules
        .iter()
        .filter_map(|m| import_declarations.get(&m.statement_span).copied())
        .collect();

    if decls.len() == requested_modules.len() {
        ctx.diagnostic_with_fix(diagnostic, |fixer| {
            merge_imports_fix(fixer, ctx, prefer_inline, &decls)
        });
    } else {
        ctx.diagnostic(diagnostic);
    }
}

fn has_namespace(decl: &ImportDeclaration) -> bool {
    decl.specifiers.as_ref().is_some_and(|specifiers| {
        specifiers
            .iter()
            .any(|s| matches!(s, ImportDeclarationSpecifier::ImportNamespaceSpecifier(_)))
    })
}

fn has_value_specifiers(decl: &ImportDeclaration) -> bool {
    decl.import_kind.is_value()
        && decl.specifiers.as_ref().is_some_and(|items| {
            items.iter().any(|item| {
                !matches!(
                    item, ImportDeclarationSpecifier::ImportSpecifier(s) if s.import_kind.is_type()
                )
            })
        })
}

fn has_named_specifiers(decl: &ImportDeclaration) -> bool {
    decl.specifiers.as_ref().is_some_and(|specifiers| {
        specifiers.iter().any(|s| matches!(s, ImportDeclarationSpecifier::ImportSpecifier(_)))
    })
}

fn default_import_name<'a>(decl: &'a ImportDeclaration<'a>) -> Option<&'a str> {
    decl.specifiers.as_ref().and_then(|specifiers| {
        specifiers.iter().find_map(|s| match s {
            ImportDeclarationSpecifier::ImportDefaultSpecifier(d) => Some(d.local.name.as_str()),
            _ => None,
        })
    })
}

fn count_newlines(source: &str) -> usize {
    source.bytes().filter(|b| *b == b'\n').count()
}

/// Skips the fix when merging would drop or relocate comments, mirroring
/// `hasProblematicComments` in eslint-plugin-import. Checks for a comment on the line just before
/// the statement, a trailing comment on the statement's last line, or a comment outside the
/// specifier braces.
fn has_problematic_comments(ctx: &LintContext, decl: &ImportDeclaration) -> bool {
    let comments = ctx.semantic().comments();
    let span = decl.span;

    let comment_before = comments
        .iter()
        .filter(|c| c.span.end <= span.start)
        .max_by_key(|c| c.span.end)
        .is_some_and(|c| count_newlines(ctx.source_range(Span::new(c.span.end, span.start))) <= 1);
    if comment_before {
        return true;
    }

    let comment_after = comments
        .iter()
        .filter(|c| c.span.start >= span.end)
        .min_by_key(|c| c.span.start)
        .is_some_and(|c| count_newlines(ctx.source_range(Span::new(span.end, c.span.start))) == 0);
    if comment_after {
        return true;
    }

    let braces = specifier_braces(ctx, decl);
    comments.iter().filter(|c| c.span.start > span.start && c.span.end < span.end).any(|c| {
        match braces {
            Some((open, close)) => c.span.end <= open || c.span.start >= close,
            None => true,
        }
    })
}

fn specifier_braces(ctx: &LintContext, decl: &ImportDeclaration) -> Option<(u32, u32)> {
    let start = decl.span.start;
    let end = decl.source.span.start;
    let open = start + ctx.find_next_token_within(start, end, "{")?;
    let close = start + ctx.find_prev_token_within(start, end, "}")?;
    (open < close).then_some((open, close))
}

struct MergeSpecifier<'a> {
    decl: &'a ImportDeclaration<'a>,
    identifiers: Vec<&'a str>,
    is_empty: bool,
    is_type: bool,
}

fn merge_imports_fix<'a>(
    fixer: RuleFixer<'_, 'a>,
    ctx: &LintContext<'a>,
    prefer_inline: bool,
    decls: &[&'a ImportDeclaration<'a>],
) -> RuleFix {
    let first = decls[0];
    let rest = &decls[1..];

    if decls.iter().any(|decl| {
        decl.source.value != first.source.value
            || decl.with_clause.is_some()
            || decl.phase.is_some()
    }) {
        return fixer.noop();
    }

    if has_namespace(first) || has_problematic_comments(ctx, first) {
        return fixer.noop();
    }

    let default_import_names: Vec<&str> =
        decls.iter().filter_map(|d| default_import_name(d)).unique().collect();
    if default_import_names.len() > 1 {
        return fixer.noop();
    }

    let mergeable: Vec<&'a ImportDeclaration<'a>> = rest
        .iter()
        .copied()
        .filter(|d| !has_namespace(d) && !has_problematic_comments(ctx, d))
        .collect();

    let specifiers: Vec<MergeSpecifier<'a>> = mergeable
        .iter()
        .copied()
        .filter_map(|decl| {
            let (open, close) = specifier_braces(ctx, decl)?;
            let identifiers =
                ctx.source_range(Span::new(open + 1, close)).split(',').collect::<Vec<_>>();
            Some(MergeSpecifier {
                decl,
                identifiers,
                is_empty: !has_named_specifiers(decl),
                is_type: decl.import_kind.is_type(),
            })
        })
        .collect();

    let unnecessary: Vec<&'a ImportDeclaration<'a>> = mergeable
        .iter()
        .copied()
        .filter(|decl| {
            !has_named_specifiers(decl)
                && !has_namespace(decl)
                && !specifiers.iter().any(|s| std::ptr::eq(s.decl, *decl))
        })
        .collect();

    let should_add_default =
        default_import_name(first).is_none() && default_import_names.len() == 1;
    let should_add_specifiers = !specifiers.is_empty();
    let should_remove_unnecessary = !unnecessary.is_empty();

    if !(should_add_default || should_add_specifiers || should_remove_unnecessary) {
        return fixer.noop();
    }

    // A mixed import would be split into separate type and value declarations again.
    if prefer_inline
        && (first.import_kind.is_type() && has_named_specifiers(first)
            || specifiers.iter().any(|s| s.is_type && !s.is_empty))
        && (has_value_specifiers(first) || mergeable.iter().any(|decl| has_value_specifiers(decl)))
        && ctx.has_competing_fix(first.span, FixKind::SafeFix, |rule| {
            matches!(rule, crate::RuleEnum::ImportConsistentTypeSpecifierStyle(style)
                if style.splits_mixed_imports(first))
        })
    {
        return fixer.noop();
    }

    let braces = specifier_braces(ctx, first);
    let import_keyword_end = first.span.start + u32::try_from("import".len()).unwrap();

    let first_is_empty = !has_named_specifiers(first);
    let first_brace_content = match braces {
        Some((open, close)) => ctx.source_range(Span::new(open + 1, close)),
        None => "",
    };
    let first_has_trailing_comma = !first_is_empty
        && braces.is_some_and(|(open, close)| {
            ctx.source_range(Span::new(open + 1, last_token_end(ctx, open, close))).ends_with(',')
        });

    let mut existing: FxHashSet<&str> = FxHashSet::default();
    if !first_is_empty {
        for id in first_brace_content.split(',') {
            existing.insert(id.trim());
        }
    }

    let should_inline_type_imports = prefer_inline
        || !first.import_kind.is_type()
        || specifiers.iter().any(|specifier| !specifier.is_type);
    let specifiers_text = build_specifiers_text(
        &specifiers,
        &mut existing,
        first_has_trailing_comma,
        first_is_empty,
        should_inline_type_imports,
    );

    let fixer = fixer.for_multifix();
    let mut fixes = fixer.new_fix_with_capacity(decls.len() + 1);

    if should_add_specifiers && should_inline_type_imports && first.import_kind.is_type() {
        if let Some(offset) = ctx.find_next_token_within(first.span.start, first.span.end, "type") {
            let type_start = first.span.start + offset;
            let mut type_end = type_start + u32::try_from("type".len()).unwrap();
            if ctx.semantic().source_text().as_bytes().get(type_end as usize) == Some(&b' ') {
                type_end += 1;
            }
            fixes.push(fixer.delete_range(Span::new(type_start, type_end)));
        }
        if let Some(first_specifiers) = &first.specifiers {
            for specifier in first_specifiers {
                if matches!(specifier, ImportDeclarationSpecifier::ImportSpecifier(_)) {
                    fixes.push(fixer.insert_text_before(specifier, "type "));
                }
            }
        }
    }

    let default_name = default_import_names.first().copied().unwrap_or("");
    if should_add_default && braces.is_none() && should_add_specifiers {
        fixes.push(fixer.insert_text_before_range(
            Span::empty(import_keyword_end),
            format!(" {default_name}, {{{specifiers_text}}} from"),
        ));
    } else if should_add_default && braces.is_none() {
        fixes.push(fixer.insert_text_before_range(
            Span::empty(import_keyword_end),
            format!(" {default_name} from"),
        ));
    } else if should_add_default && let Some((open, close)) = braces {
        fixes.push(fixer.insert_text_before_range(
            Span::empty(import_keyword_end),
            format!(" {default_name},"),
        ));
        if should_add_specifiers {
            fixes.push(merge_into_braces(&fixer, ctx, open, close, &specifiers_text));
        }
    } else if !should_add_default && braces.is_none() && should_add_specifiers {
        if first.specifiers.as_ref().is_none_or(|s| s.is_empty()) {
            fixes.push(fixer.insert_text_before_range(
                Span::empty(import_keyword_end),
                format!(" {{{specifiers_text}}} from"),
            ));
        } else if let Some(first_default) = first.specifiers.as_ref().and_then(|s| s.first()) {
            fixes.push(fixer.insert_text_after(first_default, format!(", {{{specifiers_text}}}")));
        }
    } else if !should_add_default && let Some((open, close)) = braces {
        fixes.push(merge_into_braces(&fixer, ctx, open, close, &specifiers_text));
    }

    for specifier in &specifiers {
        push_removal(&mut fixes, &fixer, ctx, specifier.decl.span);
    }
    for decl in &unnecessary {
        push_removal(&mut fixes, &fixer, ctx, decl.span);
    }

    fixes.with_message("Merge duplicate imports into a single import statement")
}

fn build_specifiers_text<'a>(
    specifiers: &[MergeSpecifier<'a>],
    existing: &mut FxHashSet<&'a str>,
    first_has_trailing_comma: bool,
    first_is_empty: bool,
    inline_type_imports: bool,
) -> String {
    let mut result = String::new();
    let mut needs_comma = !first_has_trailing_comma && !first_is_empty;

    for specifier in specifiers {
        let mut specifier_text = String::new();
        for cur in &specifier.identifiers {
            let trimmed = cur.trim();
            if trimmed.is_empty() {
                continue;
            }
            if is_only_comments(trimmed) {
                if existing.insert(trimmed) {
                    specifier_text.push_str(trimmed);
                    if ends_with_line_comment(trimmed) {
                        specifier_text.push('\n');
                    }
                }
                continue;
            }
            let with_type: Cow<str> = if inline_type_imports && specifier.is_type {
                if ends_with_line_comment(trimmed) {
                    Cow::Owned(format!("type {trimmed}\n"))
                } else {
                    Cow::Owned(format!("type {trimmed}"))
                }
            } else if ends_with_line_comment(trimmed) {
                Cow::Owned(format!("{trimmed}\n"))
            } else if cur.contains('\n') {
                Cow::Borrowed(strip_leading_inline_whitespace(cur.trim_end()))
            } else {
                Cow::Borrowed(trimmed)
            };
            if existing.contains(trimmed) {
                continue;
            }
            existing.insert(trimmed);
            if specifier_text.is_empty() {
                specifier_text.push_str(&with_type);
            } else {
                specifier_text.push(',');
                specifier_text.push_str(&with_type);
            }
        }

        if needs_comma && !specifier.is_empty && !specifier_text.is_empty() {
            result.push(',');
        }
        result.push_str(&specifier_text);
        if !specifier.is_empty {
            needs_comma = true;
        }
    }

    result
}

fn ends_with_line_comment(text: &str) -> bool {
    text.rsplit('\n').next().unwrap_or(text).contains("//")
}

/// The end of the last token before `close`, skipping whitespace and comments, like
/// `getTokenBefore(closeBrace)` in eslint-plugin-import. E.g. the `,` in `{ a, /* b */ }`.
fn last_token_end(ctx: &LintContext, open: u32, close: u32) -> u32 {
    let mut end = close;
    loop {
        let text = ctx.source_range(Span::new(open + 1, end)).trim_end();
        let text_end = open + 1 + u32::try_from(text.len()).unwrap();
        match ctx.semantic().comments_range(open + 1..text_end).next_back() {
            Some(comment) if comment.span.end >= text_end => end = comment.span.start,
            _ => return text_end,
        }
    }
}

/// Whether `text` is only comments, e.g. after the trailing comma in `{ a, /* b */ }`.
fn is_only_comments(text: &str) -> bool {
    let mut rest = text.trim_start();
    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix("/*") {
            let Some(end) = after.find("*/") else {
                return false;
            };
            rest = after[end + 2..].trim_start();
        } else if let Some(after) = rest.strip_prefix("//") {
            rest = after.find(is_line_terminator).map_or("", |i| &after[i..]).trim_start();
        } else {
            return false;
        }
    }
    true
}

fn strip_leading_inline_whitespace(text: &str) -> &str {
    text.trim_start_matches(|c: char| c.is_whitespace() && c != '\n')
}

fn merge_into_braces<'a>(
    fixer: &RuleFixer<'_, 'a>,
    ctx: &LintContext<'a>,
    open: u32,
    close: u32,
    specifiers_text: &str,
) -> RuleFix {
    let content = ctx.source_range(Span::new(open + 1, close));
    let trailing_whitespace_len = content.len() - content.trim_end().len();
    if content.trim().is_empty() {
        fixer.replace(Span::new(open + 1, close), specifiers_text.to_string())
    } else if trailing_whitespace_len > 0 {
        let trailing = &content[content.len() - trailing_whitespace_len..];
        let content_end = close - u32::try_from(trailing_whitespace_len).unwrap();
        let after_line_comment = ctx
            .semantic()
            .comments_range(open + 1..content_end)
            .next_back()
            .is_some_and(|comment| comment.is_line() && comment.span.end >= content_end);
        let separator = if after_line_comment
            && !specifiers_text.is_empty()
            && !specifiers_text.starts_with('\n')
        {
            "\n"
        } else {
            ""
        };
        fixer.replace(
            Span::new(content_end, close + 1),
            format!("{separator}{specifiers_text}{trailing}}}"),
        )
    } else {
        fixer.insert_text_before_range(Span::empty(close), specifiers_text.to_string())
    }
}

fn push_removal<'a>(
    fixes: &mut RuleFix,
    fixer: &RuleFixer<'_, 'a>,
    ctx: &LintContext<'a>,
    span: Span,
) {
    let end = span.end
        + match &ctx.source_text().as_bytes()[span.end as usize..] {
            [b'\r', b'\n', ..] => 2,
            [b'\n', ..] => 1,
            _ => 0,
        };
    fixes.push(fixer.delete_range(Span::new(span.start, end)));
}

#[test]
fn test() {
    use serde_json::json;

    use crate::tester::Tester;

    let pass = vec![
        (r#"import "./malformed.js""#, None),
        (r"import { x } from './foo'; import { y } from './bar'", None),
        (r#"import foo from "234artaf"; import { shoop } from "234q25ad""#, None),
        (r"import { x } from './foo'; import type { y } from './foo'", None),
        // #1107: Using different query strings that trigger different webpack loaders.
        // Test camelCase option
        (
            r"import x from './bar?optionX'; import y from './bar?optionY';",
            Some(json!([{ "considerQueryString": true }])),
        ),
        (
            r"import x from './foo'; import y from './bar';",
            Some(json!([{ "considerQueryString": true }])),
        ),
        // #1538: It is impossible to import namespace and other in one line, so allow this.
        (r"import * as ns from './foo'; import { y } from './foo'", None),
        (r"import { y } from './foo'; import * as ns from './foo'", None),
        // TypeScript
        (r"import type { x } from './foo'; import y from './foo'", None),
        (r"import type x from './foo'; import type y from './bar'", None),
        (r"import type {x} from './foo'; import type {y} from './bar'", None),
        (r"import type x from './foo'; import type {y} from './foo'", None),
        (
            r"import type {} from './module';
        import {} from './module2';",
            None,
        ),
        (
            r"import type { Identifier } from 'module';

        declare module 'module2' {
        import type { Identifier } from 'module';
        }

        declare module 'module3' {
        import type { Identifier } from 'module';
        }",
            None,
        ),
        (r"import { type x } from './foo'; import y from './foo'", None),
        (r"import { type x } from './foo'; import { y } from './foo'", None),
        (r"import { type x } from './foo'; import type y from 'foo'", None),
        (r"import { x } from './foo'; export { x } from './foo'", None),
        // for cases in https://github.com/import-js/eslint-plugin-import/issues/2750
        (r"import type * as something from './foo'; import type y from './foo';", None),
        (r"import type * as something from './foo'; import type { y } from './foo';", None),
        (r"import type y from './foo'; import type * as something from './foo';", None),
        (r"import type { y } from './foo'; import type * as something from './foo';", None),
        // type + import
        (r"import type * as something from './foo'; import y from './foo';", None),
        (r"import type * as something from './foo'; import { y } from './foo';", None),
        (r"import y from './foo'; import type * as something from './foo';", None),
        (r"import { y } from './foo'; import type * as something from './foo';", None),
        // A type-only import is not a duplicate of a bare side-effect import.
        (r"import type { Foo } from './foo'; import './foo';", None),
        (
            r"import type { Foo } from './foo'; import './foo';",
            Some(json!([{ "preferInline": true }])),
        ),
        (
            r"import './foo'; import type { Foo } from './foo';",
            Some(json!([{ "prefer-inline": true }])),
        ),
        (r"import type {} from './foo'; import './foo';", None),
        (r"import type {} from './foo'; import './foo';", Some(json!([{ "preferInline": true }]))),
        (r"import { RouterModule, Routes } from '@angular/router';", None),
        (
            r#"import { compile } from "../src/macro.ts" with { type: "macro" };
import { compile as compileNoMacro } from "../src/macro.ts";"#,
            None,
        ),
        (
            r"import {x} from './foo' with { type: 'json' }; import {y} from './foo' with { type: 'css' };",
            None,
        ),
        (
            r"import {x} from './foo' with { mode: 'one' }; import {y} from './foo' with { mode: 'two' };",
            None,
        ),
        (
            r"import {x} from './foo' with { mode: 'one' }; import {y} from './foo' with { other: 'one' };",
            None,
        ),
        (
            r"import {x} from './foo' with { type: 'json' }; import {y} from './foo' with { type: 'json', mode: 'one' };",
            None,
        ),
        (r"import './foo' with { type: 'json' }; import './foo';", None),
        (r"import * as x from './foo' with { type: 'json' }; import * as y from './foo';", None),
        (
            r"import './foo'; import type { Foo } from './foo'; import { Bar } from './foo' with { type: 'macro' };",
            Some(json!([{ "prefer-inline": true }])),
        ),
        (r"import type * as React from 'react'; import { type ReactElement } from 'react'", None),
        (r"import type * as ReactTypes from 'react'; import * as ReactRuntime from 'react'", None),
        (
            r"import type React from 'react'; import { type ReactElement } from 'react'",
            Some(json!([{ "prefer-inline": true }])),
        ),
        (
            r"import type ReactTypes from 'react'; import ReactRuntime from 'react'",
            Some(json!([{ "prefer-inline": true }])),
        ),
        (r"import * as ReactRuntime from 'react'; import type * as ReactTypes from 'react'", None),
        (
            r"import type * as ReactTypes from 'react'; import * as ReactRuntime from 'react'",
            Some(json!([{ "prefer-inline": true }])),
        ),
        (r"import { a, type B, c, type D } from './foo'; import * as ns from './foo'", None),
    ];

    let fail = vec![
        (r"import { x } from './foo'; import { y } from './foo'", None),
        (r"import {x} from './foo'; import {y} from './foo'; import { z } from './foo'", None),
        // #1107: Using different query strings without considerQueryString (default false)
        // These should be flagged as duplicates because query strings are ignored by default
        (r"import x from './bar.js?optionX'; import y from './bar?optionX';", None),
        (r"import x from './bar?optionX'; import y from './bar?optionY';", None),
        (r"import x from './bar?optionX'; import y from './bar.js?optionX';", None),
        // #1107: Using same query strings with considerQueryString: true
        // Same file + same query string = duplicate
        (
            r"import x from './bar?optionX'; import y from './bar.js?optionX';",
            Some(json!([{ "considerQueryString": true }])),
        ),
        // #86: duplicate unresolved modules should be flagged
        (r"import foo from 'non-existent'; import bar from 'non-existent';", None),
        (r"import type { x } from './foo'; import type { y } from './foo'", None),
        (r"import './foo'; import './foo'", None),
        (
            r"import { x, /* x */ } from './foo'; import {//y
        y//y2
        } from './foo'",
            None,
        ),
        (r"import {x} from './foo'; import {} from './foo'", None),
        (r"import {a} from './foo'; import { a } from './foo'", None),
        (
            r"import {a,b} from './foo'; import { b, c } from './foo'; import {b,c,d} from './foo'",
            None,
        ),
        (r"import {a} from './foo'; import { a/*,b*/ } from './foo'", None),
        (r"import {a} from './foo'; import { a } from './foo'", None),
        (
            r"import {a,b} from './foo'; import { b, c } from './foo'; import {b,c,d} from './foo'",
            None,
        ),
        (r"import {a} from './foo'; import { a/*,b*/ } from './foo'", None),
        (
            r"import {x} from './foo'; import {} from './foo'; import {/*c*/} from './foo'; import {y} from './foo'",
            None,
        ),
        (r"import { } from './foo'; import {x} from './foo'", None),
        (r"import './foo'; import {x} from './foo'", None),
        (r"import'./foo'; import {x} from './foo'", None),
        (
            r"import './foo'; import { /*x*/} from './foo'; import {//y
        } from './foo'; import {z} from './foo'",
            None,
        ),
        (r"import './foo'; import def, {x} from './foo'", None),
        (r"import './foo'; import def from './foo'", None),
        (r"import def from './foo'; import {x} from './foo'", None),
        (r"import {x} from './foo'; import def from './foo'", None),
        (r"import{x} from './foo'; import def from './foo'", None),
        (r"import {x} from './foo'; import def, {y} from './foo'", None),
        (r"import * as ns1 from './foo'; import * as ns2 from './foo'", None),
        (r"import * as ns from './foo'; import {x} from './foo'; import {y} from './foo'", None),
        (
            r"import {x} from './foo'; import * as ns from './foo'; import {y} from './foo'; import './foo'",
            None,
        ),
        (
            r"// some-tool-disable-next-line
            import {x} from './foo'
            import {//y
        y} from './foo'",
            None,
        ),
        (
            r"import {x} from './foo'
            // some-tool-disable-next-line
            import {y} from './foo'",
            None,
        ),
        (
            r"import {x} from './foo' // some-tool-disable-line
            import {y} from './foo'",
            None,
        ),
        (
            r"import {x} from './foo'
            import {y} from './foo' // some-tool-disable-line",
            None,
        ),
        (
            r"import {x} from './foo'
            /* comment */ import {y} from './foo'",
            None,
        ),
        (
            r"import {x} from './foo'
            import {y} from './foo' /* comment
            multiline */",
            None,
        ),
        (
            r"import {x} from './foo'
        import {y} from './foo'
        // some-tool-disable-next-line",
            None,
        ),
        (
            r"import {x} from './foo'
        // comment

        import {y} from './foo'",
            None,
        ),
        (
            r"import {x} from './foo'
            import/* comment */{y} from './foo'",
            None,
        ),
        (
            r"import {x} from './foo'
            import/* comment */'./foo'",
            None,
        ),
        (
            r"import {x} from './foo'
            import{y}/* comment */from './foo'",
            None,
        ),
        (
            r"import {x} from './foo'
            import{y}from/* comment */'./foo'",
            None,
        ),
        (
            r"import {x} from
            // some-tool-disable-next-line
            './foo'
            import {y} from './foo'",
            None,
        ),
        (
            r"import { Foo } from './foo';
        import { Bar } from './foo';
        export const value = {}",
            None,
        ),
        (
            r"import { Foo } from './foo';
        import Bar from './foo';
        export const value = {}",
            None,
        ),
        (
            r"import {
              DEFAULT_FILTER_KEYS,
              BULK_DISABLED,
            } from '../constants';
            import React from 'react';
            import {
              BULK_ACTIONS_ENABLED
            } from '../constants';

            const TestComponent = () => {
              return <div>
              </div>;
            }

            export default TestComponent;",
            None,
        ),
        (
            r"import {A1,} from 'foo';
            import {B1,} from 'foo';
            import {C1,} from 'foo';

            import {
            A2,
            } from 'bar';
            import {
            B2,
            } from 'bar';
            import {
            C2,
            } from 'bar';",
            None,
        ),
        // TypeScript
        (r"import type x from './foo'; import type y from './foo'", None),
        (r"import type x from './foo'; import type x from './foo'", None),
        (r"import type {x} from './foo'; import type {y} from './foo'", None),
        // prefer-inline: false (default) - inline type and type imports are in same category
        (r"import {type x} from './foo'; import type {y} from './foo'", None),
        // prefer-inline: true - inline type and type imports are in same category
        (
            r"import {type x} from 'foo'; import type {y} from 'foo'",
            Some(json!([{ "prefer-inline": true }])),
        ),
        // prefer-inline: true - swapped order (type import first, then inline type)
        (
            r"import type {x} from 'foo'; import {type y} from 'foo'",
            Some(json!([{ "prefer-inline": true }])),
        ),
        // prefer-inline: false (default)
        (r"import {type x} from 'foo'; import type {y} from 'foo'", None),
        // prefer-inline: true - both inline type imports
        (
            r"import {type x} from './foo'; import {type y} from './foo'",
            Some(json!([{ "prefer-inline": true }])),
        ),
        // prefer-inline: false (default) - both inline type imports
        (r"import {type x} from './foo'; import {type y} from './foo'", None),
        (r"import {AValue, type x, BValue} from './foo'; import {type y} from './foo'", None),
        // #2834 Detect duplicates across type and regular imports with prefer-inline: true
        // Test prefer-inline with camelCase (legacy)
        (
            r"import {AValue} from './foo'; import type {AType} from './foo'",
            Some(json!([{ "preferInline": true }])),
        ),
        // Test prefer-inline with kebab-case (primary, matches ESLint)
        (
            r"import {AValue} from './foo'; import type {AType} from './foo'",
            Some(json!([{ "prefer-inline": true }])),
        ),
        // Genuine duplicates still reported (two type-only imports merge under prefer-inline).
        (
            r"import type {x} from './foo'; import type {y} from './foo'",
            Some(json!([{ "preferInline": true }])),
        ),
        // A side-effect import is still redundant when a value import also exists.
        (
            r"import './foo'; import { Bar } from './foo'; import type { Foo } from './foo'",
            Some(json!([{ "preferInline": true }])),
        ),
        (
            r"import './foo'; import type { Foo } from './foo'; import type { Bar } from './foo'",
            Some(json!([{ "preferInline": true }])),
        ),
        (
            r"import './foo'; import './foo'; import type { Foo } from './foo'",
            Some(json!([{ "preferInline": true }])),
        ),
        (
            r"import { type Foo } from './foo'; import './foo'",
            Some(json!([{ "preferInline": true }])),
        ),
        (
            r"import {x} from './foo' with { type: 'json' }; import {y} from './foo' with { type: 'json' };",
            None,
        ),
        (
            r"import {x} from './foo' with { type: 'json', mode: 'one' }; import {y} from './foo' with { 'mode': 'one', 'type': 'json' };",
            None,
        ),
        (r"import {x} from './foo' with {}; import {y} from './foo';", None),
        (
            r"import {x} from './foo' with { type: 'json' }; import {y} from './foo' with { type: 'css' }; import {z} from './foo' with { type: 'json' };",
            None,
        ),
        (r"import './foo' with { mode: 'one' }; import './foo' with { mode: 'one' };", None),
        (
            r"import * as x from './foo' with { mode: 'one' }; import * as y from './foo' with { mode: 'one' };",
            None,
        ),
        (r"import '}{'; import '}{';", None),
        (r"import { x } from './bar'; import { y } from './bar.js';", None),
        (
            r#"import { Foo } from "someImport";
import {
  BarLongNameToEnsureLineBreak,
  BazManLongNameToEnsureLineBreak,
} from "someImport";
import { Qux } from "someImport";
"#,
            None,
        ),
        (r"import type * as React from './foo'; import type * as ReactDOM from './foo'", None),
        (
            r"import type {Observable} from './foo'; import {from} from './foo'",
            Some(json!([{ "prefer-inline": true }])),
        ),
    ];

    let fix = vec![
        (
            r"import { x } from './foo'; import { y } from './foo'",
            r"import { x,y } from './foo'; ",
            None,
        ),
        (
            r"import {x} from './foo'; import {y} from './foo'; import { z } from './foo'",
            r"import {x,y,z} from './foo';  ",
            None,
        ),
        (
            r"import {a} from 'foo'; import {b,} from 'foo'; import {c} from 'foo'",
            r"import {a,b,c} from 'foo';  ",
            None,
        ),
        (r"import './foo'; import {x} from './foo'", r"import {x} from './foo'; ", None),
        (
            r"import def from './foo'; import {x} from './foo'",
            r"import def, {x} from './foo'; ",
            None,
        ),
        (
            r"import {x} from './foo'; import def from './foo'",
            r"import def, {x} from './foo'; ",
            None,
        ),
        (r"import './foo'; import def, {x} from './foo'", r"import def, {x} from './foo'; ", None),
        (r"import './foo'; import def from './foo'", r"import def from './foo'; ", None),
        (r"import './foo'; import './foo'", r"import './foo'; ", None),
        (r"import {x} from './foo'; import {} from './foo'", r"import {x} from './foo'; ", None),
        (
            r"import type {x} from './foo'; import type {y} from './foo'",
            r"import type {x,y} from './foo'; ",
            None,
        ),
        (
            r"import {AValue} from './foo'; import type {AType} from './foo'",
            r"import {AValue,type AType} from './foo'; ",
            Some(json!([{ "prefer-inline": true }])),
        ),
        (
            r"import type {x} from 'foo'; import {type y} from 'foo'",
            r"import {type x,type y} from 'foo'; ",
            Some(json!([{ "prefer-inline": true }])),
        ),
        (
            r"import type { ZodError } from 'zod'; import { ZodParsedType, util, type ZodIssue } from 'zod'",
            r"import { type ZodError,ZodParsedType,util,type ZodIssue } from 'zod'; ",
            None,
        ),
        (
            r"import { ZodParsedType, util, type ZodIssue } from 'zod'; import type { ZodError } from 'zod'",
            r"import { ZodParsedType, util, type ZodIssue,type ZodError } from 'zod'; ",
            None,
        ),
        (
            r"import {Foo, type Existing} from 'm';
import type {Bar // comment
} from 'm'",
            r"import {Foo, type Existing,type Bar // comment
} from 'm';
",
            None,
        ),
        // Namespace as the first import cannot be merged.
        (
            r"import * as ns1 from './foo'; import * as ns2 from './foo'",
            r"import * as ns1 from './foo'; import * as ns2 from './foo'",
            None,
        ),
        // Conflicting default names cannot be merged.
        (
            r"import type x from './foo'; import type y from './foo'",
            r"import type x from './foo'; import type y from './foo'",
            None,
        ),
        // A problematic comment on the first import blocks the fix.
        (
            r"import {x} from './foo' // some-tool-disable-line
            import {y} from './foo'",
            r"import {x} from './foo' // some-tool-disable-line
            import {y} from './foo'",
            None,
        ),
        // Merging multiple named specifiers from both imports.
        (
            r"import {a,b} from 'foo'; import {c,d} from 'foo'",
            r"import {a,b,c,d} from 'foo'; ",
            None,
        ),
        // A top-level type import merges into a value import as inline type specifiers.
        (
            r"import type {a,b} from 'foo'; import {c,d} from 'foo'",
            r"import {type a,type b,c,d} from 'foo'; ",
            Some(json!([{ "prefer-inline": true }])),
        ),
        // A trailing comma in the first import is preserved when appending specifiers.
        (r"import {a,} from 'foo'; import {b} from 'foo'", r"import {a,b} from 'foo'; ", None),
        // Imports with different query strings must not be merged, even when the rule considers
        // them duplicates for reporting purposes.
        (
            r"import {x} from './foo?one'; import {y} from './foo?two'",
            r"import {x} from './foo?one'; import {y} from './foo?two'",
            None,
        ),
        // Import attributes can change module semantics and must not be discarded by a merge.
        (
            r"import {x} from './foo' with { type: 'json' }; import {y} from './foo' with { type: 'json' }",
            r"import {x} from './foo' with { type: 'json' }; import {y} from './foo' with { type: 'json' }",
            None,
        ),
        (r"import '}{'; import '}{';", r"import '}{'; ", None),
        (r"import '{}'; import '{}';", r"import '{}'; ", None),
        (r"import '{'; import '{';", r"import '{'; ", None),
        (r"import '}'; import '}';", r"import '}'; ", None),
        (r"import '{}'; import {x} from '{}';", r"import {x} from '{}'; ", None),
        (r"import '}{'; import def from '}{';", r"import def from '}{'; ", None),
        (r"import def from '}{'; import '}{';", r"import def from '}{'; ", None),
        (r"import def from '{}'; import {x} from '{}';", r"import def, {x} from '{}'; ", None),
        (r"import {x} from '}{'; import '}{';", r"import {x} from '}{'; ", None),
        (r"import {} from '}{'; import {x} from '}{';", r"import {x} from '}{'; ", None),
        (r"import def, {} from '}{'; import {x} from '}{';", r"import def, {x} from '}{'; ", None),
        (
            r"import {x} from 'foo'; import {'}{' as y} from 'foo';",
            r"import {x,'}{' as y} from 'foo'; ",
            None,
        ),
        (
            r"import {'}' as x} from 'foo'; import {y} from 'foo';",
            r"import {'}' as x,y} from 'foo'; ",
            None,
        ),
        (
            r"import {x} from '}{';
import { /* }{ */ y } from '}{';",
            r"import {x,/* }{ */ y} from '}{';
",
            None,
        ),
        (
            "import {\n  a, // comment\n} from 'foo';\nimport { b } from 'foo';",
            "import {\n  a, // comment\nb\n} from 'foo';\n",
            None,
        ),
        (
            "import {\n  a, /* comment */\n} from 'foo';\nimport { b } from 'foo';",
            "import {\n  a, /* comment */b\n} from 'foo';\n",
            None,
        ),
        (
            "import { a, // comment  \n} from 'foo';\nimport { b } from 'foo';",
            "import { a, // comment\nb  \n} from 'foo';\n",
            None,
        ),
        (
            "import { a, //   \n} from 'foo';\nimport { b } from 'foo';",
            "import { a, //\nb   \n} from 'foo';\n",
            None,
        ),
        (
            "import { a, /* first */ // comment \t\n} from 'foo';\nimport { b } from 'foo';",
            "import { a, /* first */ // comment\nb \t\n} from 'foo';\n",
            None,
        ),
        (
            "import { a } from 'foo';\nimport { b, // note\n} from 'foo';\nimport { c } from 'foo';",
            "import { a,b// note\n,c } from 'foo';\n",
            None,
        ),
        (
            "import { a } from 'foo';\nimport { b, /* note */ } from 'foo';\n\nimport { c } from 'foo';",
            "import { a,b/* note */,c } from 'foo';\n\n",
            None,
        ),
        (
            "import { a } from 'foo';\nimport { b, // note\n c } from 'foo';",
            "import { a,b,// note\n c } from 'foo';\n",
            None,
        ),
        (
            "import { a } from 'foo';\nimport { b, // note\r c } from 'foo';",
            "import { a,b,// note\r c\n } from 'foo';\n",
            None,
        ),
        (
            "import { a } from 'foo';\nimport { b, // note\r\n c } from 'foo';",
            "import { a,b,// note\r\n c } from 'foo';\n",
            None,
        ),
        (
            "import { a } from 'foo';\nimport { b, // note\u{2028} c } from 'foo';",
            "import { a,b,// note\u{2028} c\n } from 'foo';\n",
            None,
        ),
        (
            "import { a } from 'foo';\nimport { b, // note\u{2029} c } from 'foo';",
            "import { a,b,// note\u{2029} c\n } from 'foo';\n",
            None,
        ),
        (
            r#"import { Foo } from "someImport";
import {
  BarLongNameToEnsureLineBreak,
  BazManLongNameToEnsureLineBreak,
} from "someImport";
import { Qux } from "someImport";
"#,
            r#"import { Foo,
  BarLongNameToEnsureLineBreak,
  BazManLongNameToEnsureLineBreak,Qux } from "someImport";
"#,
            None,
        ),
        (
            r"import type * as React from './foo'; import type * as ReactDOM from './foo'",
            r"import type * as React from './foo'; import type * as ReactDOM from './foo'",
            None,
        ),
        (
            r"import type {Observable} from './foo'; import {from} from './foo'",
            r"import {type Observable,from} from './foo'; ",
            Some(json!([{ "prefer-inline": true }])),
        ),
        (
            "import { bar } from 'pkg';\r\nimport type { Foo } from 'pkg';\r\n",
            "import { bar,type Foo } from 'pkg';\r\n",
            Some(json!([{ "prefer-inline": true }])),
        ),
    ];

    Tester::new(NoDuplicates::NAME, NoDuplicates::PLUGIN, pass, fail)
        .change_rule_path("index.ts")
        .with_import_plugin(true)
        .expect_fix(fix)
        .test_and_snapshot();
}
