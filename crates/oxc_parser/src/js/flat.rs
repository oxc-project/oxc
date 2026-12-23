//! Experimental expression storage for reusable define values.
//! Rows are immutable after parsing. Only the insertion boundary allocates JS nodes.

use oxc_allocator::{Allocator, ArenaVec};
use oxc_ast::ast::{ArrayExpressionElement, Expression, IdentifierName};
use oxc_data_structures::brands::{BrandOrigin, BrandScope};
use oxc_span::{SourceType, Span};
use oxc_syntax::{
    node::NodeIdCounter,
    operator::{BinaryOperator, LogicalOperator},
    precedence::Precedence,
};

use super::operator::{kind_to_precedence, map_binary_operator, map_logical_operator};
use crate::{
    NoTokensParserConfig, ParseOptions, ParserAstBuilder, ParserImpl, ValidSource, lexer::Kind,
};

#[derive(Clone, Copy)]
struct ExprId(u32);

#[derive(Clone, Copy)]
enum Row {
    Identifier,
    String,
    Integer(u32),
    Boolean(bool),
    Null,
    Member(ExprId, Span),
    Binary(ExprId, BinaryOperator, ExprId),
    Logical(ExprId, LogicalOperator, ExprId),
    Parens(ExprId),
    Array { start: u32, len: u32 },
}

const _: () = assert!(size_of::<Row>() == 16);

struct Rows<'a> {
    nodes: ArenaVec<'a, Row>,
    spans: ArenaVec<'a, Span>,
    extra: ArenaVec<'a, ExprId>,
}

/// An immutable JS expression template. IDs are local to this template and
/// unrelated to the destination program's semantic node IDs.
pub struct FlatExpression<'a> {
    source: &'a str,
    rows: Rows<'a>,
    root: ExprId,
}

impl<'a> FlatExpression<'a> {
    /// Parse a small, already validated JS define directly into rows.
    /// Returns `None` outside the supported grammar or size budget. This is
    /// not a syntax validator. Use the regular parser for diagnostics.
    pub fn try_parse(source: &str, allocator: &'a Allocator) -> Option<Self> {
        let source = allocator.alloc_str(source);
        let input = ValidSource::from_str(source, SourceType::default(), allocator).ok()?;
        // Growing interleaved arena vectors strands the old buffers until reset.
        // Estimate one row per three bytes, capped for long string literals.
        let capacity = source.len().div_ceil(3).min(16);
        let mut rows = Rows {
            nodes: ArenaVec::with_capacity_in(capacity, &allocator),
            spans: ArenaVec::with_capacity_in(capacity, &allocator),
            extra: ArenaVec::new_in(&allocator),
        };
        let root = BrandOrigin::scope_within(|origin, _: BrandScope<'_, 'a>| {
            let mut parser =
                ParserImpl::new(input, ParseOptions::default(), NoTokensParserConfig, origin);
            parser.token = parser.lexer.first_token_without_hashbang();
            let mut pending = [ExprId(0); 256];
            let root = rows.parse(&mut parser, Precedence::Comma, 0, &mut pending)?;
            (parser.at(Kind::Eof)
                && parser.lexer.errors.is_empty()
                && parser.errors.is_empty()
                && parser.fatal_error.is_none())
            .then_some(root)
        })?;
        Some(Self { source, rows, root })
    }

    /// Build a fresh mutable subtree for insertion into a program.
    pub fn instantiate(&self, allocator: &'a Allocator, next: NodeIdCounter<'_>) -> Expression<'a> {
        let builder = ParserAstBuilder::new(allocator);
        builder.next_node_id.set(next.get());
        let expr = self.view(self.root).build(&builder);
        next.set(builder.next_node_id.get());
        expr
    }

    fn view(&self, id: ExprId) -> ExprRef<'_, 'a> {
        ExprRef { tree: self, id }
    }
}

struct ExprRef<'tree, 'a> {
    tree: &'tree FlatExpression<'a>,
    id: ExprId,
}

impl<'a> ExprRef<'_, 'a> {
    fn build(self, builder: &ParserAstBuilder<'a>) -> Expression<'a> {
        let tree = self.tree;
        let index = self.id.0 as usize;
        let span = tree.rows.spans[index];
        let child = |id| tree.view(id).build(builder);
        match tree.rows.nodes[index] {
            Row::Identifier => {
                Expression::new_identifier(span, span.source_text(tree.source), builder)
            }
            Row::String => {
                let raw = span.source_text(tree.source);
                Expression::new_string_literal(
                    span,
                    &raw[1..raw.len() - 1],
                    Some(raw.into()),
                    builder,
                )
            }
            Row::Integer(value) => Expression::new_numeric_literal(
                span,
                f64::from(value),
                Some(span.source_text(tree.source).into()),
                builder,
            ),
            Row::Boolean(value) => Expression::new_boolean_literal(span, value, builder),
            Row::Null => Expression::new_null_literal(span, builder),
            Row::Member(object, property) => Expression::new_static_member_expression(
                span,
                child(object),
                IdentifierName::new(property, property.source_text(tree.source), builder),
                false,
                builder,
            ),
            Row::Binary(left, op, right) => {
                Expression::new_binary_expression(span, child(left), op, child(right), builder)
            }
            Row::Logical(left, op, right) => {
                Expression::new_logical_expression(span, child(left), op, child(right), builder)
            }
            Row::Parens(inner) => {
                Expression::new_parenthesized_expression(span, child(inner), builder)
            }
            Row::Array { start, len } => {
                let ids = &tree.rows.extra[start as usize..(start + len) as usize];
                let elements = ArenaVec::from_iter_in(
                    ids.iter().map(|&id| ArrayExpressionElement::from(child(id))),
                    builder,
                );
                Expression::new_array_expression(span, elements, builder)
            }
        }
    }
}

impl Rows<'_> {
    // Bound both parser recursion and the depth of left-associated rows
    // traversed during insertion. Larger inputs use the ordinary parser.
    fn push(&mut self, row: Row, span: Span) -> Option<ExprId> {
        let id = u8::try_from(self.nodes.len()).ok()?;
        self.nodes.push(row);
        self.spans.push(span);
        Some(ExprId(u32::from(id)))
    }

    fn parse(
        &mut self,
        p: &mut ParserImpl<'_, NoTokensParserConfig>,
        min: Precedence,
        depth: u8,
        pending: &mut [ExprId],
    ) -> Option<ExprId> {
        if depth >= 32 || p.at(Kind::Eof) || p.cur_token().escaped() {
            return None;
        }
        let start = p.cur_start();
        let kind = p.cur_kind();
        let raw = p.cur_src();
        p.bump_any();
        let row = match kind {
            Kind::Ident => Row::Identifier,
            Kind::Str if raw.len() >= 2 => Row::String,
            Kind::Decimal if raw == "0" || !raw.starts_with('0') => Row::Integer(raw.parse().ok()?),
            Kind::True | Kind::False => Row::Boolean(kind == Kind::True),
            Kind::Null => Row::Null,
            Kind::LParen => {
                let inner = self.parse(p, Precedence::Comma, depth + 1, pending)?;
                if !p.eat(Kind::RParen) {
                    return None;
                }
                Row::Parens(inner)
            }
            Kind::LBrack => {
                // Nested arrays finish first; only append a complete contiguous list.
                // Reuse one scratch slot per possible row, across all arrays.
                let mut count = 0;
                while !p.at(Kind::RBrack) {
                    let id = self.parse(p, Precedence::Comma, depth + 1, &mut pending[count..])?;
                    *pending.get_mut(count)? = id;
                    count += 1;
                    if !p.eat(Kind::Comma) {
                        break;
                    }
                }
                if !p.eat(Kind::RBrack) {
                    return None;
                }
                let start = u32::try_from(self.extra.len()).ok()?;
                let len = u32::try_from(count).ok()?;
                self.extra.extend_from_slice(&pending[..count]);
                Row::Array { start, len }
            }
            _ => return None,
        };
        let mut left = self.push(row, p.end_span(start))?;
        while p.eat(Kind::Dot) {
            if !p.at(Kind::Ident) || p.cur_token().escaped() {
                return None;
            }
            let property = p.cur_token().span();
            p.bump_any();
            left = self.push(Row::Member(left, property), p.end_span(start))?;
        }
        // Share the JS parser's operator table. Leave TS assertions, re-lexed
        // angles, and coalesce mixing diagnostics to the full parser.
        while let Some(prec) = kind_to_precedence(p.cur_kind()) {
            let op = p.cur_kind();
            if matches!(op, Kind::As | Kind::Satisfies | Kind::RAngle | Kind::Question2)
                || p.cur_token().escaped()
            {
                return None;
            }
            if prec < min || (prec == min && op != Kind::Star2) {
                break;
            }
            p.bump_any();
            let right = self.parse(p, prec, depth + 1, pending)?;
            let row = if op.is_logical_operator() {
                Row::Logical(left, map_logical_operator(op), right)
            } else {
                Row::Binary(left, map_binary_operator(op), right)
            };
            left = self.push(row, p.end_span(start))?;
        }
        Some(left)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Source;

    #[test]
    fn matches_parser_including_spans_and_ids() {
        let arena = Allocator::default();
        for source in [
            "[env.mode, a + b * c, true, 'prod']",
            " [[], [false, [null, 0]], 'π', ] ",
            "α.β.gamma && (a || b)",
            "a ** b ** c - d - e",
            "x /* comment */ === 42",
            "((a + b) * c)",
        ] {
            let template = FlatExpression::try_parse(source, &arena).unwrap();
            let expected_ids = NodeIdCounter::with_start_in(17, &arena);
            let actual_ids = NodeIdCounter::with_start_in(17, &arena);
            for _ in 0..2 {
                let expected = Source::from_str(source, SourceType::default(), &arena)
                    .parse_expression_with_node_ids(expected_ids)
                    .unwrap();
                let actual = template.instantiate(&arena, actual_ids);
                assert_eq!(format!("{actual:?}"), format!("{expected:?}"), "{source}");
                assert_eq!(actual_ids.get(), expected_ids.get());
            }
        }
    }

    #[test]
    fn falls_back_without_partial_results() {
        let arena = Allocator::default();
        for source in [
            "",
            "a +",
            "a()",
            "[,]",
            "1e2",
            "a >> b",
            "a ?? b",
            r"'a\nb'",
            r"a.\u0062",
            "a.b?.c",
            "({x: 0})",
            "a; b",
        ] {
            assert!(FlatExpression::try_parse(source, &arena).is_none(), "{source}");
        }
        let deep = format!("{}a{}", "(".repeat(40), ")".repeat(40));
        assert!(FlatExpression::try_parse(&deep, &arena).is_none());
        assert!(FlatExpression::try_parse(&"a+".repeat(300), &arena).is_none());
    }
}
