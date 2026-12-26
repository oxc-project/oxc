use oxc_syntax::{
    operator::{
        AssignmentOperator, BinaryOperator, LogicalOperator, UnaryOperator, UpdateOperator,
    },
    precedence::Precedence,
};

use crate::lexer::Kind;

// The precedence lookup also identifies the AST operator. Logical operators
// and TypeScript assertions have precedence, but use different AST nodes.
static INFIX_OPERATORS: [(Option<Precedence>, Option<BinaryOperator>); 256] = {
    const fn binary(
        precedence: Precedence,
        operator: BinaryOperator,
    ) -> (Option<Precedence>, Option<BinaryOperator>) {
        (Some(precedence), Some(operator))
    }

    let mut table = [(None, None); 256];
    table[Kind::Question2 as usize] = (Some(Precedence::NullishCoalescing), None);
    table[Kind::Pipe2 as usize] = (Some(Precedence::LogicalOr), None);
    table[Kind::Amp2 as usize] = (Some(Precedence::LogicalAnd), None);
    table[Kind::Pipe as usize] = binary(Precedence::BitwiseOr, BinaryOperator::BitwiseOR);
    table[Kind::Caret as usize] = binary(Precedence::BitwiseXor, BinaryOperator::BitwiseXOR);
    table[Kind::Amp as usize] = binary(Precedence::BitwiseAnd, BinaryOperator::BitwiseAnd);
    table[Kind::Eq2 as usize] = binary(Precedence::Equals, BinaryOperator::Equality);
    table[Kind::Eq3 as usize] = binary(Precedence::Equals, BinaryOperator::StrictEquality);
    table[Kind::Neq as usize] = binary(Precedence::Equals, BinaryOperator::Inequality);
    table[Kind::Neq2 as usize] = binary(Precedence::Equals, BinaryOperator::StrictInequality);
    table[Kind::LAngle as usize] = binary(Precedence::Compare, BinaryOperator::LessThan);
    table[Kind::RAngle as usize] = binary(Precedence::Compare, BinaryOperator::GreaterThan);
    table[Kind::LtEq as usize] = binary(Precedence::Compare, BinaryOperator::LessEqualThan);
    table[Kind::GtEq as usize] = binary(Precedence::Compare, BinaryOperator::GreaterEqualThan);
    table[Kind::Instanceof as usize] = binary(Precedence::Compare, BinaryOperator::Instanceof);
    table[Kind::In as usize] = binary(Precedence::Compare, BinaryOperator::In);
    table[Kind::ShiftLeft as usize] = binary(Precedence::Shift, BinaryOperator::ShiftLeft);
    table[Kind::ShiftRight as usize] = binary(Precedence::Shift, BinaryOperator::ShiftRight);
    table[Kind::ShiftRight3 as usize] =
        binary(Precedence::Shift, BinaryOperator::ShiftRightZeroFill);
    table[Kind::Plus as usize] = binary(Precedence::Add, BinaryOperator::Addition);
    table[Kind::Minus as usize] = binary(Precedence::Add, BinaryOperator::Subtraction);
    table[Kind::Star as usize] = binary(Precedence::Multiply, BinaryOperator::Multiplication);
    table[Kind::Slash as usize] = binary(Precedence::Multiply, BinaryOperator::Division);
    table[Kind::Percent as usize] = binary(Precedence::Multiply, BinaryOperator::Remainder);
    table[Kind::Star2 as usize] = binary(Precedence::Exponentiation, BinaryOperator::Exponential);
    table[Kind::As as usize] = (Some(Precedence::Compare), None);
    table[Kind::Satisfies as usize] = (Some(Precedence::Compare), None);
    table
};

#[inline]
pub fn kind_to_precedence(kind: Kind) -> Option<Precedence> {
    INFIX_OPERATORS[kind as usize].0
}

#[inline]
pub fn infix_operator(kind: Kind) -> (Option<Precedence>, Option<BinaryOperator>) {
    INFIX_OPERATORS[kind as usize]
}

#[inline]
pub fn map_unary_operator(kind: Kind) -> UnaryOperator {
    match kind {
        Kind::Minus => UnaryOperator::UnaryNegation,
        Kind::Plus => UnaryOperator::UnaryPlus,
        Kind::Bang => UnaryOperator::LogicalNot,
        Kind::Tilde => UnaryOperator::BitwiseNot,
        Kind::Typeof => UnaryOperator::Typeof,
        Kind::Void => UnaryOperator::Void,
        Kind::Delete => UnaryOperator::Delete,
        _ => unreachable!("Unary Operator: {kind:?}"),
    }
}

#[inline]
pub fn map_logical_operator(kind: Kind) -> LogicalOperator {
    match kind {
        Kind::Pipe2 => LogicalOperator::Or,
        Kind::Amp2 => LogicalOperator::And,
        Kind::Question2 => LogicalOperator::Coalesce,
        _ => unreachable!("Logical Operator: {kind:?}"),
    }
}

#[inline]
pub fn map_update_operator(kind: Kind) -> UpdateOperator {
    match kind {
        Kind::Plus2 => UpdateOperator::Increment,
        Kind::Minus2 => UpdateOperator::Decrement,
        _ => unreachable!("Update Operator: {kind:?}"),
    }
}

// One lookup both recognizes the token and supplies the AST operator.
static ASSIGNMENT_OPERATOR_TABLE: [Option<AssignmentOperator>; 256] = {
    let mut table = [None; 256];
    table[Kind::Eq as usize] = Some(AssignmentOperator::Assign);
    table[Kind::PlusEq as usize] = Some(AssignmentOperator::Addition);
    table[Kind::MinusEq as usize] = Some(AssignmentOperator::Subtraction);
    table[Kind::StarEq as usize] = Some(AssignmentOperator::Multiplication);
    table[Kind::SlashEq as usize] = Some(AssignmentOperator::Division);
    table[Kind::PercentEq as usize] = Some(AssignmentOperator::Remainder);
    table[Kind::ShiftLeftEq as usize] = Some(AssignmentOperator::ShiftLeft);
    table[Kind::ShiftRightEq as usize] = Some(AssignmentOperator::ShiftRight);
    table[Kind::ShiftRight3Eq as usize] = Some(AssignmentOperator::ShiftRightZeroFill);
    table[Kind::PipeEq as usize] = Some(AssignmentOperator::BitwiseOR);
    table[Kind::CaretEq as usize] = Some(AssignmentOperator::BitwiseXOR);
    table[Kind::AmpEq as usize] = Some(AssignmentOperator::BitwiseAnd);
    table[Kind::Amp2Eq as usize] = Some(AssignmentOperator::LogicalAnd);
    table[Kind::Pipe2Eq as usize] = Some(AssignmentOperator::LogicalOr);
    table[Kind::Question2Eq as usize] = Some(AssignmentOperator::LogicalNullish);
    table[Kind::Star2Eq as usize] = Some(AssignmentOperator::Exponential);
    table
};

#[inline]
pub fn map_assignment_operator(kind: Kind) -> Option<AssignmentOperator> {
    let operator = ASSIGNMENT_OPERATOR_TABLE[kind as usize];
    debug_assert_eq!(operator.is_some(), kind.is_assignment_operator());
    operator
}
