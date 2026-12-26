//! Visit binary and logical expression in a loop without recursion.
//!
//! Reference: <https://github.com/evanw/esbuild/blob/78f89e41d5e8a7088f4820351c6305cc339f8820/internal/js_printer/js_printer.go#L3266>

use std::ops::Not;

use oxc_ast::ast::{
    BinaryExpression, Expression, LogicalExpression, ParenthesizedExpression, TSType,
    TSTypeQueryExprName,
};
use oxc_syntax::{
    node::NodeId,
    operator::{BinaryOperator, LogicalOperator},
    precedence::{GetPrecedence, Precedence},
};

use crate::{
    Codegen, Context, Operator, cjs_module_lexer,
    comment::Slot,
    r#gen::{
        GenExpr, closes_type_arguments, has_angle, parenthesize_check_type_of_intersection_type,
        parenthesize_check_type_of_union_type,
    },
};

#[derive(Clone, Copy)]
pub enum Binaryish<'a> {
    Binary(&'a BinaryExpression<'a>),
    Logical(&'a LogicalExpression<'a>),
}

impl<'a> Binaryish<'a> {
    fn node_id(&self) -> NodeId {
        match self {
            Self::Binary(e) => e.node_id(),
            Self::Logical(e) => e.node_id(),
        }
    }

    fn left_operand(&self) -> &'a Expression<'a> {
        match self {
            Self::Binary(e) => &e.left,
            Self::Logical(e) => &e.left,
        }
    }

    pub fn left(&self) -> &'a Expression<'a> {
        self.left_operand().without_parentheses()
    }

    pub fn right(&self) -> &'a Expression<'a> {
        match self {
            Self::Binary(e) => e.right.without_parentheses(),
            Self::Logical(e) => e.right.without_parentheses(),
        }
    }

    pub fn operator(&self) -> BinaryishOperator {
        match self {
            Self::Binary(e) => BinaryishOperator::Binary(e.operator),
            Self::Logical(e) => BinaryishOperator::Logical(e.operator),
        }
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum BinaryishOperator {
    Binary(BinaryOperator),
    Logical(LogicalOperator),
}

impl BinaryishOperator {
    fn is_binary(self) -> bool {
        matches!(self, Self::Binary(_))
    }
}

fn print_binary_operator(op: BinaryOperator, p: &mut Codegen) {
    let operator = op.as_str();
    if op.is_keyword() {
        p.print_space_before_identifier();
        p.print_str(operator);
    } else {
        let op: Operator = op.into();
        p.print_space_before_operator(op);
        p.print_str(operator);
        p.prev_op = Some(op);
        p.prev_op_end = p.code().len();
    }
}

impl BinaryishOperator {
    fn r#gen(self, p: &mut Codegen) {
        match self {
            Self::Binary(op) => print_binary_operator(op, p),
            Self::Logical(op) => p.print_str(op.as_str()),
        }
    }
}

impl GetPrecedence for BinaryishOperator {
    fn precedence(&self) -> Precedence {
        match self {
            Self::Binary(op) => op.precedence(),
            Self::Logical(op) => op.precedence(),
        }
    }
}

fn lower_precedence(precedence: Precedence) -> Precedence {
    match precedence {
        Precedence::Lowest | Precedence::Comma => Precedence::Lowest,
        Precedence::Spread => Precedence::Comma,
        Precedence::Yield => Precedence::Spread,
        Precedence::Assign => Precedence::Yield,
        Precedence::Conditional => Precedence::Assign,
        Precedence::NullishCoalescing => Precedence::Conditional,
        Precedence::LogicalOr => Precedence::NullishCoalescing,
        Precedence::LogicalAnd => Precedence::LogicalOr,
        Precedence::BitwiseOr => Precedence::LogicalAnd,
        Precedence::BitwiseXor => Precedence::BitwiseOr,
        Precedence::BitwiseAnd => Precedence::BitwiseXor,
        Precedence::Equals => Precedence::BitwiseAnd,
        Precedence::Compare => Precedence::Equals,
        Precedence::Shift => Precedence::Compare,
        Precedence::Add => Precedence::Shift,
        Precedence::Multiply => Precedence::Add,
        Precedence::Exponentiation => Precedence::Multiply,
        Precedence::Prefix => Precedence::Exponentiation,
        Precedence::Postfix => Precedence::Prefix,
        Precedence::New => Precedence::Postfix,
        Precedence::Call => Precedence::New,
        Precedence::Member => Precedence::Call,
    }
}

/// Whether a `<` printed after `ty` would be read as the start of its type arguments.
fn takes_type_arguments(ty: &TSType) -> bool {
    match ty {
        TSType::TSTypeReference(reference) => reference.type_arguments.is_none(),
        TSType::TSTypeQuery(query) => match &query.expr_name {
            // In `typeof import("a").B<T>`, the type arguments are on the import type.
            TSTypeQueryExprName::TSImportType(import) => import.type_arguments.is_none(),
            _ => query.type_arguments.is_none(),
        },
        TSType::TSImportType(import) => import.type_arguments.is_none(),
        // These end in a closing token, after which `<` is an operator.
        TSType::TSArrayType(_)
        | TSType::TSIndexedAccessType(_)
        | TSType::TSTupleType(_)
        | TSType::TSTypeLiteral(_)
        | TSType::TSMappedType(_)
        | TSType::TSTemplateLiteralType(_)
        | TSType::TSParenthesizedType(_) => false,
        // These end in another type.
        TSType::TSTypeOperatorType(ty) => takes_type_arguments(&ty.type_annotation),
        // A last member which the printer parenthesizes ends in `)`.
        TSType::TSUnionType(ty) => ty.types.last().is_some_and(|ty| {
            !parenthesize_check_type_of_union_type(ty) && takes_type_arguments(ty)
        }),
        TSType::TSIntersectionType(ty) => ty.types.last().is_some_and(|ty| {
            !parenthesize_check_type_of_intersection_type(ty) && takes_type_arguments(ty)
        }),
        TSType::TSFunctionType(ty) => takes_type_arguments(&ty.return_type.type_annotation),
        TSType::TSConstructorType(ty) => takes_type_arguments(&ty.return_type.type_annotation),
        TSType::TSConditionalType(ty) => takes_type_arguments(&ty.false_type),
        TSType::TSTypePredicate(ty) => {
            ty.type_annotation.as_ref().is_some_and(|ty| takes_type_arguments(&ty.type_annotation))
        }
        _ => !ty.is_keyword_or_literal(),
    }
}

#[derive(Clone, Copy)]
pub struct BinaryExpressionVisitor<'a> {
    e: Binaryish<'a>,
    precedence: Precedence,
    ctx: Context,
    left_precedence: Precedence,
    operator: BinaryishOperator,
    wrap: bool,
    keep_left_parens: bool,
    right_precedence: Precedence,
    /// Whether a `>` which could close type arguments follows this `|` or `&` chain.
    closer_follows: bool,
}

impl<'a> BinaryExpressionVisitor<'a> {
    fn new(
        e: Binaryish<'a>,
        precedence: Precedence,
        ctx: Context,
        parent_operator: BinaryishOperator,
    ) -> Self {
        Self {
            e,
            precedence,
            ctx,
            left_precedence: Precedence::Lowest,
            operator: parent_operator,
            wrap: false,
            keep_left_parens: false,
            right_precedence: Precedence::Lowest,
            closer_follows: false,
        }
    }

    pub fn gen_expr(e: Binaryish<'_>, p: &mut Codegen<'a>, precedence: Precedence, ctx: Context) {
        // SAFETY: The stack is shared with nested calls. Each call drains only the entries
        // it pushed, so the extended borrow is never used after this call returns.
        let e = unsafe { std::mem::transmute::<Binaryish<'_>, Binaryish<'a>>(e) };
        let mut v = Self::new(e, precedence, ctx, e.operator());
        let stack_bottom = p.binary_expr_stack.len();
        loop {
            v.check_and_prepare(p);

            let left = v.e.left_operand();
            // Keep a leading line comment inside the operand after stripping parentheses,
            // e.g. `return (// comment\nx) + y`.
            let (left, keep_left_parens) = if p.has_any_comments_in_slot(Slot::Leading)
                && p.has_leading_comments(left.node_id())
                && !matches!(left, Expression::ParenthesizedExpression(_))
                && !crate::comment::is_pife_function(left)
            {
                p.print_ascii_byte(b'(');
                p.print_inline_leading_comments(left.node_id());
                v.left_precedence = Precedence::Lowest;
                (left, true)
            } else {
                prepare_operand(p, left, &mut v.left_precedence)
            };
            v.keep_left_parens = keep_left_parens;
            let left_ctx = v.operand_context(v.left_precedence);
            let left_binary = match left {
                Expression::BinaryExpression(e) => Some(Binaryish::Binary(e)),
                Expression::LogicalExpression(e) => Some(Binaryish::Logical(e)),
                _ => None,
            };

            let Some(left_binary) = left_binary else {
                if !cjs_module_lexer::try_print_equality_string(p, v.operator, left) {
                    left.gen_expr(p, v.left_precedence, left_ctx);
                }
                v.visit_right_and_finish(p);
                break;
            };

            p.binary_expr_stack.push(v);
            let closer_follows = v.closer_follows;
            v = Self::new(left_binary, v.left_precedence, left_ctx, v.operator);
            v.closer_follows = closer_follows;
        }

        loop {
            let len = p.binary_expr_stack.len();
            if len == 0 || len - 1 < stack_bottom {
                break;
            }
            let v = p.binary_expr_stack.pop().unwrap();
            v.visit_right_and_finish(p);
        }
    }

    fn check_and_prepare(&mut self, p: &mut Codegen) {
        let e = self.e;
        let operator = e.operator();
        let operator_precedence = operator.precedence();

        // We don't need to print parentheses if both sides use the same logical operator
        // For example: `(a     &&     b)         && c` should be printed as `a && b && c`
        //                      ^^  e.operator()  ^^ self.operator
        let precedence_check = self.precedence >= operator_precedence
            && (self.operator.is_binary() || self.precedence != self.operator.precedence());

        self.operator = operator;
        self.wrap = precedence_check
            || (self.operator == BinaryishOperator::Binary(BinaryOperator::In)
                && self.ctx.intersects(Context::FORBID_IN));

        if self.wrap {
            p.print_ascii_byte(b'(');
            // `for (1 * (x == a in b);;);`
            //           ^^^^^^^^^^^^ has been wrapped in parens, so it doesn't need to
            //                        print parens for `a in b` again.
            self.ctx &= Context::FORBID_IN.not();
        }

        // Set by a `|` or `&` parent, unless parentheses close this operation off.
        let closer_follows = std::mem::take(&mut self.closer_follows) && !self.wrap;

        let lower_precedence = lower_precedence(operator_precedence);
        self.left_precedence = lower_precedence;
        self.right_precedence = operator_precedence;

        match operator {
            BinaryishOperator::Logical(LogicalOperator::Coalesce) => {
                if let Expression::LogicalExpression(logical_expr) = e.left()
                    && matches!(logical_expr.operator, LogicalOperator::And | LogicalOperator::Or)
                {
                    self.left_precedence = Precedence::Prefix;
                }
                if let Expression::LogicalExpression(logical_expr) = e.right()
                    && matches!(logical_expr.operator, LogicalOperator::And | LogicalOperator::Or)
                {
                    self.right_precedence = Precedence::Prefix;
                }
            }
            BinaryishOperator::Binary(BinaryOperator::Exponential) => {
                // The base of `**` must be an `UpdateExpression`, so a unary/await base
                // must be parenthesized. Negative numbers and BigInts print with a
                // leading `-`, i.e. as a unary operator.
                self.left_precedence = if matches!(
                    e.left(),
                    Expression::UnaryExpression(_)
                        | Expression::AwaitExpression(_)
                        | Expression::TSTypeAssertion(_)
                        | Expression::NumericLiteral(_)
                        | Expression::BigIntLiteral(_)
                ) {
                    Precedence::Call
                } else {
                    operator_precedence
                };
                self.right_precedence = lower_precedence;
            }
            BinaryishOperator::Binary(BinaryOperator::BitwiseOR | BinaryOperator::BitwiseAnd) => {
                // Without parentheses, `|` or `&` becomes part of the type in
                // `(value as Type) | other` or `(value satisfies Type) & other`.
                if matches!(
                    e.left(),
                    Expression::TSAsExpression(_) | Expression::TSSatisfiesExpression(_)
                ) {
                    self.left_precedence = Precedence::Compare;
                }
                // They also join types: `(a < b) | c > /d/` reads as `a<b | c> /d/`.
                // A chain tells its left side about a closing `>`, to search each operand once.
                if p.is_typescript {
                    self.closer_follows = closer_follows || has_angle(p, e.right(), true);
                    if closer_follows && has_angle(p, e.right(), false) {
                        self.right_precedence = Precedence::Prefix;
                    }
                    let is_chain = matches!(
                        e.left(),
                        Expression::BinaryExpression(left) if matches!(
                            left.operator,
                            BinaryOperator::BitwiseOR | BinaryOperator::BitwiseAnd
                        )
                    );
                    if self.closer_follows && !is_chain && has_angle(p, e.left(), false) {
                        self.left_precedence = Precedence::Prefix;
                    }
                }
            }
            BinaryishOperator::Binary(
                operator @ (BinaryOperator::LessThan | BinaryOperator::GreaterThan),
            ) if p.is_typescript => {
                // `(a < b) > /c/` reads as `a<b> /c/`, and `(a < b) < (c >> /d/)` as
                // `a<b<c>> /d/`. In `(value as Type) < other`, `<` would extend the type.
                let is_ambiguous = match e.left() {
                    Expression::BinaryExpression(left)
                        if left.operator == BinaryOperator::LessThan =>
                    {
                        matches!(e, Binaryish::Binary(e) if closes_type_arguments(p, e))
                            || has_angle(p, e.right(), true)
                    }
                    Expression::TSAsExpression(left) => {
                        operator == BinaryOperator::LessThan
                            && takes_type_arguments(&left.type_annotation)
                    }
                    Expression::TSSatisfiesExpression(left) => {
                        operator == BinaryOperator::LessThan
                            && takes_type_arguments(&left.type_annotation)
                    }
                    _ => false,
                };
                if is_ambiguous {
                    self.left_precedence = Precedence::Compare;
                }
            }

            _ => {}
        }
    }

    fn operand_context(&self, precedence: Precedence) -> Context {
        // Only operands already wrapped for comments use Lowest. The existing parentheses
        // also protect an `in` expression in a `for` initializer.
        if precedence == Precedence::Lowest { self.ctx - Context::FORBID_IN } else { self.ctx }
    }

    fn visit_right_and_finish(&self, p: &mut Codegen) {
        if self.keep_left_parens || p.has_any_comments_in_slot(Slot::Trailing) {
            let left = self.e.left_operand();
            if let Expression::ParenthesizedExpression(paren) = left {
                close_commented_parens(p, paren, self.keep_left_parens);
            }
            p.print_inline_trailing_comments(left.node_id());
            if self.keep_left_parens && !matches!(left, Expression::ParenthesizedExpression(_)) {
                p.print_ascii_byte(b')');
            }
            p.print_soft_space_after_comments();
        } else {
            p.print_soft_space();
        }
        self.operator.r#gen(p);
        p.print_soft_space();
        let right = match self.e {
            Binaryish::Logical(expr) => &expr.right,
            Binaryish::Binary(expr) => &expr.right,
        };
        if p.has_any_comments_in_slot(Slot::Dangling)
            && let Some(comments) = p.take_comments(self.e.node_id(), Slot::Dangling)
        {
            p.print_expression_comment_groups(right, false, comments);
        } else if p.has_any_comments_in_slot(Slot::Leading) {
            p.print_leading_comments_before_expression(right);
        }
        let wrap_right = p.has_trailing_comments(right.node_id());
        if wrap_right {
            p.print_ascii_byte(b'(');
        }
        let mut precedence = if wrap_right { Precedence::Lowest } else { self.right_precedence };
        let (operand, keep_right_parens) = prepare_operand(p, right, &mut precedence);
        if !cjs_module_lexer::try_print_equality_string(p, self.operator, operand) {
            operand.gen_expr(p, precedence, self.operand_context(precedence));
        }
        if let Expression::ParenthesizedExpression(paren) = right
            && (keep_right_parens || p.has_any_comments_in_slot(Slot::Trailing))
        {
            close_commented_parens(p, paren, keep_right_parens);
        }
        if wrap_right {
            p.print_inline_trailing_comments(right.node_id());
            p.print_ascii_byte(b')');
        }
        if self.wrap {
            // After `)` the comment would attach to the outer operator on reparse.
            p.print_inline_trailing_comments(self.e.node_id());
            p.print_ascii_byte(b')');
        }
    }
}

fn has_inner_leading_comments(p: &Codegen, mut expr: &Expression<'_>) -> bool {
    while let Expression::ParenthesizedExpression(paren) = expr {
        expr = &paren.expression;
        if p.has_leading_comments(expr.node_id()) {
            return true;
        }
    }
    false
}

// Keep binary chains on the iterative stack and equality strings on the CJS printing path.
// Other expressions handle their own commented parentheses in `ParenthesizedExpression`.
#[inline]
fn prepare_operand<'a>(
    p: &mut Codegen,
    expr: &'a Expression<'a>,
    precedence: &mut Precedence,
) -> (&'a Expression<'a>, bool) {
    if !matches!(expr, Expression::ParenthesizedExpression(_)) {
        return (expr, false);
    }
    prepare_parenthesized_operand(p, expr, precedence)
}

#[inline(never)]
fn prepare_parenthesized_operand<'a>(
    p: &mut Codegen,
    mut expr: &'a Expression<'a>,
    precedence: &mut Precedence,
) -> (&'a Expression<'a>, bool) {
    let inner = expr.without_parentheses();
    if !p.has_any_comments_in_slot(Slot::Trailing) && !p.has_any_comments_in_slot(Slot::Leading) {
        return (inner, false);
    }
    let keep_all = p.has_any_comments_in_slot(Slot::Leading)
        && has_inner_leading_comments(p, expr)
        && !crate::comment::is_pife_function(inner);
    if !keep_all
        && !matches!(
            inner,
            Expression::BinaryExpression(_)
                | Expression::LogicalExpression(_)
                | Expression::StringLiteral(_)
        )
    {
        return (expr, false);
    }
    while let Expression::ParenthesizedExpression(paren) = expr {
        expr = &paren.expression;
        if keep_all || p.has_trailing_comments(expr.node_id()) {
            p.print_ascii_byte(b'(');
            *precedence = Precedence::Lowest;
            if keep_all {
                p.print_inline_leading_comments(expr.node_id());
            }
        }
    }
    (inner, keep_all)
}

// Unwind only the parentheses, from the innermost comment out.
fn close_commented_parens(p: &mut Codegen, paren: &ParenthesizedExpression<'_>, keep_all: bool) {
    if let Expression::ParenthesizedExpression(inner) = &paren.expression {
        close_commented_parens(p, inner, keep_all);
    }
    if let Some(comments) = p.take_comments(paren.expression.node_id(), Slot::Trailing) {
        p.print_after_token(&comments);
        p.print_ascii_byte(b')');
    } else if keep_all {
        p.print_ascii_byte(b')');
    }
}
