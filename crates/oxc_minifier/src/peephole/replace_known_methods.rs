use std::{borrow::Cow, fmt::Write, mem};

use oxc_allocator::{ArenaBox, ArenaVec, GetAllocator, StringBuilder, TakeIn};
use oxc_ast::{ast::*, builder::AstBuilder};
use oxc_compat::ESFeature;
use oxc_ecmascript::{
    ArrayJoin, GlobalContext, ToBigInt, ToIntegerIndex, ToJsString, ToNumber, ToUint32,
    constant_evaluation::{
        ConstantEvaluation, ConstantValue, DetermineValueType, IsLiteralValue, ValueType,
    },
    side_effects::{MayHaveSideEffects, is_regexp_syntax_supported},
};
use oxc_span::{GetSpan, SPAN};
use oxc_str::{JSChar, JSStr, JSStrBuilder};
use rustc_hash::FxHashSet;

use crate::{TraverseCtx, generated::ancestor::Ancestor, literal_size};

use super::PeepholeOptimizations;

type Arguments<'a> = ArenaVec<'a, Argument<'a>>;

enum ConcatAction<'a> {
    Keep,
    FoldInner,
    Merge,
    Template(JSStr<'a>, usize),
}

/// Minimize With Known Methods
/// <https://github.com/google/closure-compiler/blob/v20240609/src/com/google/javascript/jscomp/PeepholeReplaceKnownMethods.java>
impl<'a> PeepholeOptimizations {
    pub fn replace_known_global_methods(node: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        let Expression::CallExpression(ce) = node else { return };

        // Use constant evaluation for known method calls
        if let Some(constant_value) = ce.evaluate_value(ctx) {
            // A folded string can print longer than the call, e.g. `'aa'.replaceAll('a', 'aaaa')`.
            if let ConstantValue::String(s) = &constant_value
                && s.len() + 2 > Self::call_size_lower_bound(ce)
            {
                return;
            }
            let new_expr = ctx.value_to_expr(ce.span, constant_value);
            ctx.replace_expression(node, new_expr);
            return;
        }

        // Handle special cases not suitable for constant evaluation
        let CallExpression { span, callee, arguments, .. } = ce.as_mut();
        let (name, object) = match &mut *callee {
            Expression::StaticMemberExpression(member) if !member.optional => {
                (member.property.name.as_str(), &mut member.object)
            }
            Expression::ComputedMemberExpression(member) if !member.optional => {
                match &member.expression {
                    Expression::StringLiteral(s) => {
                        let Some(name) = s.value.as_str() else { return };
                        (name, &mut member.object)
                    }
                    _ => return,
                }
            }
            _ => return,
        };
        let replacement = match name {
            "concat" => Self::try_fold_concat(*span, arguments, callee, ctx),
            "join" => Self::try_fold_array_join(*span, arguments, object, ctx),
            "reverse" if arguments.is_empty() => Self::try_fold_array_reverse(object, ctx),
            "slice" if arguments.len() <= 2 => Self::try_fold_array_slice(arguments, object, ctx),
            "pow" => Self::try_fold_pow(*span, arguments, object, ctx),
            "of" => Self::try_fold_array_of(*span, arguments, object, ctx),
            "keys" if ctx.is_global_expr("Object", object) => {
                Self::try_fold_object_keys(*span, arguments, ctx)
            }
            _ => None,
        };
        if let Some(replacement) = replacement {
            ctx.replace_expression(node, replacement);
        }
    }

    /// Lower bound for the minified size of a call, measured from its parts rather than its
    /// span, which is stale after an operand is inlined and includes source whitespace.
    pub(super) fn call_size_lower_bound(ce: &CallExpression<'a>) -> usize {
        fn size(e: &Expression) -> usize {
            match e {
                Expression::StringLiteral(s) => s.value.len() + 2,
                Expression::NumericLiteral(n) => literal_size::finite_number(n.value).unwrap_or(1),
                Expression::Identifier(ident) => ident.name.len(),
                Expression::StaticMemberExpression(m) => {
                    size(&m.object) + 1 + m.property.name.len()
                }
                Expression::ComputedMemberExpression(m) => {
                    size(&m.object) + 2 + size(&m.expression)
                }
                _ => e.span().size() as usize,
            }
        }
        let args =
            ce.arguments.iter().map(|arg| arg.as_expression().map_or(1, size)).sum::<usize>();
        size(&ce.callee) + 2 + args + ce.arguments.len().saturating_sub(1)
    }

    /// `Math.pow(a, b)` -> `+(a) ** +b`
    fn try_fold_pow(
        span: Span,
        arguments: &mut Arguments<'a>,
        object: &Expression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        if !ctx.supports_feature(ESFeature::ES2016ExponentiationOperator) {
            return None;
        }
        if !ctx.is_global_expr("Math", object) || !Self::validate_arguments(arguments, 2) {
            return None;
        }

        let second_arg = arguments.pop().expect("checked len above").into_expression();
        let first_arg = arguments.pop().expect("checked len above").into_expression();

        let wrap_with_unary_plus_if_needed = |expr: Expression<'a>| {
            if expr.value_type(ctx).is_number() {
                expr
            } else {
                Expression::new_unary_expression(SPAN, UnaryOperator::UnaryPlus, expr, ctx)
            }
        };

        Some(Expression::new_binary_expression(
            span,
            // see [`PeepholeOptimizations::is_binary_operator_that_does_number_conversion`] why it does not require `wrap_with_unary_plus_if_needed` here
            first_arg,
            BinaryOperator::Exponential,
            wrap_with_unary_plus_if_needed(second_arg),
            ctx,
        ))
    }

    fn try_fold_array_of(
        span: Span,
        arguments: &mut Arguments<'a>,
        object: &Expression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        if !ctx.is_global_expr("Array", object) {
            return None;
        }
        Some(Expression::new_array_expression(
            span,
            ArenaVec::from_iter_in(arguments.drain(..).map(ArrayExpressionElement::from), ctx),
            ctx,
        ))
    }

    /// `Object.keys({ b: 0, 1: 0 })` -> `["1", "b"]`
    fn try_fold_object_keys(
        span: Span,
        arguments: &Arguments<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        let [arg] = arguments.as_slice() else { return None };
        let arg = arg.as_expression()?;
        let elements = match arg {
            Expression::ObjectExpression(object) => Self::object_literal_keys(object, ctx)?,
            Expression::ArrayExpression(array) => {
                if array.elements.iter().any(|e| e.is_spread() || e.may_have_side_effects(ctx)) {
                    return None;
                }
                let mut buffer = itoa::Buffer::new();
                let mut keys = ArenaVec::with_capacity_in(array.elements.len(), ctx);
                for (i, element) in array.elements.iter().enumerate() {
                    if !element.is_elision() {
                        let name = Str::from_str_in(buffer.format(i), ctx);
                        keys.push(ArrayExpressionElement::new_string_literal(
                            SPAN, name, None, ctx,
                        ));
                    }
                }
                keys
            }
            Expression::RegExpLiteral(_) => ArenaVec::new_in(ctx),
            _ if matches!(
                arg.value_type(ctx),
                ValueType::Number | ValueType::BigInt | ValueType::Boolean
            ) && arg.is_literal_value(false, ctx)
                && !arg.may_have_side_effects(ctx) =>
            {
                ArenaVec::new_in(ctx)
            }
            _ => return None,
        };
        Some(Expression::new_array_expression(span, elements, ctx))
    }

    fn object_literal_keys(
        object: &ObjectExpression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<ArenaVec<'a, ArrayExpressionElement<'a>>> {
        let mut seen = FxHashSet::default();
        let mut keys = Vec::new();
        for property in &object.properties {
            let key = property.key()?;
            if property.may_have_side_effects(ctx) {
                return None;
            }
            let name = if let Some(expr) = key.as_expression() {
                expr.evaluate_value(ctx)?.into_js_str(ctx)?
            } else {
                key.literal_name()?.into_js_str_in(ctx)
            };
            // Only a non-computed colon definition sets the prototype.
            if name == "__proto__"
                && !key.is_computed()
                && matches!(property, ObjectPropertyKind::ObjectProperty(prop) if !prop.shorthand)
            {
                continue;
            }
            if !seen.insert(name) {
                continue;
            }
            // Array indices precede other names, which retain their first insertion order.
            // 2^32 - 1 is not an array index, so it can also stand for all non-index names.
            let index = match name.as_bytes() {
                [b'0'] => 0,
                [b'1'..=b'9', ..] => name.as_str().and_then(|s| s.parse().ok()).unwrap_or(u32::MAX),
                _ => u32::MAX,
            };
            keys.push((index, name));
        }
        keys.sort_by_key(|&(index, _)| index);
        Some(ArenaVec::from_iter_in(
            keys.into_iter()
                .map(|(_, name)| ArrayExpressionElement::new_string_literal(SPAN, name, None, ctx)),
            ctx,
        ))
    }

    /// `[].concat(a).concat(b)` -> `[].concat(a, b)`
    /// `"".concat(a).concat(b)` -> `"".concat(a, b)`
    pub fn replace_concat_chain(node: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        if matches!(ctx.parent(), Ancestor::StaticMemberExpressionObject(member) if member.property().name == "concat")
        {
            return;
        }

        let span = node.span();
        let mut current = &mut *node;
        let mut calls: ArenaVec<'_, &mut Arguments<'a>> = ArenaVec::new_in(ctx);
        let action = loop {
            let Expression::CallExpression(call) = &*current else { return };
            let Expression::StaticMemberExpression(member) = &call.callee else { return };
            if member.optional || member.property.name != "concat" {
                return;
            }
            let ordered =
                std::iter::once(&call.arguments).chain(calls.iter().rev().map(|args| &**args));
            match &member.object {
                Expression::CallExpression(_) => {
                    let Expression::CallExpression(call) = current else { unreachable!() };
                    let CallExpression { arguments, callee, .. } = call.as_mut();
                    let Expression::StaticMemberExpression(member) = callee else { unreachable!() };
                    calls.push(arguments);
                    current = &mut member.object;
                }
                _ if calls.is_empty() => return,
                Expression::ArrayExpression(_) => {
                    if Self::array_concat_calls_can_merge(ordered, ctx) {
                        break ConcatAction::Merge;
                    }
                    break ConcatAction::FoldInner;
                }
                Expression::StringLiteral(base) => {
                    break Self::string_concat_action(base.value, ordered, ctx);
                }
                _ => return,
            }
        };
        let Expression::CallExpression(call) = current else { unreachable!() };
        let CallExpression { span: inner_span, callee, arguments, .. } = call.as_mut();
        let flatten = |arguments| {
            std::iter::once(arguments)
                .chain(calls.into_iter().rev())
                .flat_map(|args| args.take_in(ctx))
        };
        let replacement = match action {
            ConcatAction::Keep => return,
            ConcatAction::FoldInner => {
                if let Some(replacement) =
                    Self::try_fold_concat(*inner_span, arguments, callee, ctx)
                {
                    ctx.replace_expression(current, replacement);
                }
                return;
            }
            ConcatAction::Merge => Expression::new_call_expression(
                span,
                callee.take_in(ctx),
                None,
                ArenaVec::from_iter_in(flatten(arguments), ctx),
                false,
                ctx,
            ),
            ConcatAction::Template(base, count) => {
                Self::fold_string_concat(span, base, flatten(arguments), count, ctx)
            }
        };
        ctx.replace_expression(node, replacement);
    }

    /// `[].concat(1, 2)` -> `[1, 2]`
    /// `"".concat(a, "b")` -> "`${a}b`"
    fn try_fold_concat(
        span: Span,
        args: &mut Arguments<'a>,
        callee: &mut Expression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        // let concat chaining reduction handle it first
        if let Ancestor::StaticMemberExpressionObject(parent_member) = ctx.parent()
            && parent_member.property().name.as_str() == "concat"
        {
            return None;
        }

        let object = match callee {
            Expression::StaticMemberExpression(member) => &mut member.object,
            Expression::ComputedMemberExpression(member) => &mut member.object,
            _ => unreachable!(),
        };
        match object {
            Expression::ArrayExpression(array_expr) => {
                let prefix = args
                    .iter()
                    .take_while(|arg| {
                        arg.as_expression().is_some_and(|expr| {
                            expr.is_literal() || matches!(expr, Expression::ArrayExpression(_))
                        })
                    })
                    .count();
                for argument in args.drain(..prefix) {
                    match argument.into_expression() {
                        Expression::ArrayExpression(mut array) => {
                            array_expr.elements.append(&mut array.elements);
                        }
                        literal => array_expr.elements.push(ArrayExpressionElement::from(literal)),
                    }
                }
                if args.is_empty() {
                    Some(object.take_in(ctx))
                } else if prefix > 0 {
                    Some(Expression::new_call_expression(
                        span,
                        callee.take_in(ctx),
                        None,
                        args.take_in(ctx),
                        false,
                        ctx,
                    ))
                } else {
                    None
                }
            }
            Expression::StringLiteral(base_str) => {
                let ConcatAction::Template(base, expression_count) =
                    Self::string_concat_action(base_str.value, std::iter::once(&*args), ctx)
                else {
                    return None;
                };
                Some(Self::fold_string_concat(span, base, args.drain(..), expression_count, ctx))
            }
            _ => None,
        }
    }

    fn string_concat_prefers_template(
        argument_count: usize,
        expression_count: usize,
        call_count: usize,
    ) -> bool {
        // Estimate the added syntax, excluding the base string and argument contents.
        let string_count = argument_count - expression_count;
        let concat_overhead =
            call_count * ".concat()".len() + argument_count + string_count * "''".len();
        let template_overhead = expression_count * "${}".len();
        template_overhead <= concat_overhead
    }

    /// Build a template after checking that each original call can interleave its arguments.
    fn fold_string_concat(
        span: Span,
        base: JSStr<'a>,
        arguments: impl Iterator<Item = Argument<'a>>,
        expression_count: usize,
        ctx: &TraverseCtx<'a>,
    ) -> Expression<'a> {
        let ast = &ctx.ast;
        let mut expressions = ArenaVec::with_capacity_in(expression_count, ast);
        let mut quasis = ArenaVec::with_capacity_in(expression_count + 1, ast);
        let mut cooked = JSStrBuilder::new_in(ctx);
        cooked.push_js_str(base);
        for argument in arguments {
            if let Argument::StringLiteral(lit) = argument {
                cooked.push_js_str(lit.value);
            } else {
                let quasi = mem::replace(&mut cooked, JSStrBuilder::new_in(ctx));
                quasis.push(Self::template_element(quasi.into_js_str(), false, ast));
                expressions.push(argument.into_expression());
            }
        }
        let tail = cooked.into_js_str();
        if expressions.is_empty() {
            return Expression::new_string_literal(span, tail, None, ast);
        }
        quasis.push(Self::template_element(tail, true, ast));
        Expression::new_template_literal(span, quasis, expressions, ast)
    }

    /// `concat` evaluates every argument before coercing any of them. Templates interleave
    /// evaluation and coercion, and flattening a chain delays the inner calls' coercions.
    /// An earlier object's coercion can observe mutations made by a later argument.
    fn string_concat_action<'b>(
        base: JSStr<'a>,
        calls: impl Iterator<Item = &'b Arguments<'a>>,
        ctx: &TraverseCtx<'a>,
    ) -> ConcatAction<'a>
    where
        'a: 'b,
    {
        let mut call_count = 0;
        let mut argument_count = 0;
        let mut expression_count = 0;
        let mut earlier_call_may_coerce = false;
        let mut can_merge = true;
        for args in calls {
            call_count += 1;
            argument_count += args.len();
            let mut may_coerce_object = false;
            for arg in args {
                let Some(expr) = arg.as_expression() else { return ConcatAction::Keep };
                expression_count += usize::from(!matches!(arg, Argument::StringLiteral(_)));
                if (may_coerce_object || earlier_call_may_coerce) && expr.may_have_side_effects(ctx)
                {
                    if may_coerce_object {
                        return ConcatAction::Keep;
                    }
                    can_merge = false;
                }
                may_coerce_object |=
                    matches!(expr.value_type(ctx), ValueType::Object | ValueType::Undetermined);
            }
            earlier_call_may_coerce |= may_coerce_object;
        }
        if (argument_count > 0 || call_count > 1)
            && ctx.supports_feature(ESFeature::ES2015TemplateLiterals)
            && Self::string_concat_prefers_template(
                argument_count,
                expression_count,
                if can_merge { 1 } else { call_count },
            )
        {
            ConcatAction::Template(base, expression_count)
        } else if can_merge && call_count > 1 {
            ConcatAction::Merge
        } else {
            ConcatAction::Keep
        }
    }

    /// Each call in an array `concat` chain reads its arguments' elements before the next call
    /// evaluates its arguments. Merging the calls delays those reads, so a later argument can
    /// mutate an earlier one first: `[].concat(arr).concat(arr.pop())`.
    /// A getter on an earlier argument can also change a value read by a later argument,
    /// even when that read has no side effects.
    fn array_concat_calls_can_merge<'b>(
        calls: impl Iterator<Item = &'b Arguments<'a>>,
        ctx: &TraverseCtx<'a>,
    ) -> bool
    where
        'a: 'b,
    {
        // A spread argument both runs an iterator and passes values that are read later.
        let mut may_read_object = false;
        for arguments in calls {
            if may_read_object
                && arguments.iter().any(|argument| {
                    argument.as_expression().is_none_or(|e| {
                        e.may_have_side_effects(ctx)
                            || (!e.is_literal_value(true, ctx)
                                && Self::is_expression_that_reference_may_change(e, ctx))
                    })
                })
            {
                return false;
            }
            may_read_object |= arguments.iter().any(|argument| {
                argument.as_expression().is_none_or(|argument| {
                    // An array literal is a fresh array that no other argument can reach.
                    !argument.is_literal()
                        && !matches!(argument, Expression::ArrayExpression(_))
                        && matches!(
                            argument.value_type(ctx),
                            ValueType::Object | ValueType::Undetermined
                        )
                })
            });
        }
        true
    }

    fn try_fold_array_reverse(
        object: &mut Expression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        let Expression::ArrayExpression(array) = object else { return None };
        for element in &array.elements {
            if !element.as_expression()?.is_literal_value(false, ctx) {
                return None;
            }
        }
        array.elements.reverse();
        Some(object.take_in(ctx))
    }

    fn try_fold_array_slice(
        arguments: &Arguments<'a>,
        object: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        let Expression::ArrayExpression(array) = object else { return None };
        let len = array.elements.len();
        let index = |arg: Option<&Argument<'a>>, default| {
            let Some(arg) = arg else { return Some(default) };
            let expr = arg.as_expression()?;
            if expr.may_have_side_effects(ctx) {
                return None;
            }
            let value = expr.evaluate_value(ctx)?;
            if matches!(value, ConstantValue::Undefined) {
                return Some(default);
            }
            let n = value.to_number(ctx)?.trunc();
            // Saturating casts map NaN to zero and infinite offsets beyond either end.
            #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let offset = n.abs() as usize;
            Some(if n < 0.0 { len.saturating_sub(offset) } else { offset.min(len) })
        };
        let start = index(arguments.first(), 0)?;
        let end = index(arguments.get(1), len)?.max(start);

        for (i, element) in array.elements.iter().enumerate() {
            if element.is_spread()
                || (!(start..end).contains(&i) && element.may_have_side_effects(ctx))
            {
                return None;
            }
        }

        for range in [end..len, 0..start] {
            for element in array.elements.drain(range) {
                if let Some(expr) = element.as_expression() {
                    ctx.drop_expression(expr);
                }
            }
        }
        Some(object.take_in(ctx))
    }

    /// `['a','b'].join()` -> `'a,b'`
    fn try_fold_array_join(
        span: Span,
        arguments: &Arguments<'a>,
        object: &Expression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        let Expression::ArrayExpression(array) = object else { return None };
        if array.may_have_side_effects(ctx) || arguments.len() > 1 {
            return None;
        }

        let separator = if let Some(argument) = arguments.first() {
            let separator = argument.as_expression()?;
            if separator.may_have_side_effects(ctx) {
                return None;
            }
            if separator.value_type(ctx).is_undefined() {
                None
            } else {
                Some(separator.to_js_string(ctx)?)
            }
        } else {
            None
        };
        let separator = separator.as_deref().unwrap_or(",");

        let per_element = array.elements.len().saturating_sub(1) * 3;
        let syntax_savings = per_element + "[].join()".len();

        let added_size = separator.len() * (array.elements.len().saturating_sub(2));

        if syntax_savings <= added_size {
            return None;
        }

        let joined = array.array_join(ctx, Some(separator))?;
        Some(Expression::new_string_literal(span, Str::from_str_in(&joined, ctx), None, ctx))
    }

    /// A template quasi holding `cooked`.
    /// The raw text borrows the cooked value when nothing needs escaping.
    fn template_element(
        cooked: JSStr<'a>,
        tail: bool,
        ast: &AstBuilder<'a>,
    ) -> TemplateElement<'a> {
        let raw = Str::from_cow_in(&Self::escape_string_for_template_literal(cooked), ast);
        TemplateElement::new(SPAN, TemplateElementValue { raw, cooked: Some(cooked) }, tail, ast)
    }

    /// Join untagged template raw text without forming an interpolation or a decimal escape
    /// across a boundary. Empty parts do not separate the neighboring source text.
    pub(super) fn concat_template_literal_raw<const N: usize>(
        mut parts: [&str; N],
        ctx: &impl GetAllocator<'a>,
    ) -> Str<'a> {
        let mut suffixes = [""; N];
        for index in 0..N {
            let Some(next) =
                parts[index + 1..].iter().find_map(|part| part.as_bytes().first().copied())
            else {
                break;
            };
            let raw = parts[index];
            if raw.ends_with('$') && next == b'{' {
                let backslashes =
                    raw[..raw.len() - 1].bytes().rev().take_while(|&byte| byte == b'\\').count();
                if backslashes % 2 == 0 {
                    // Escape the opening brace, leaving any preceding backslashes unchanged.
                    suffixes[index] = "\\";
                }
            } else if raw.ends_with("\\0") && next.is_ascii_digit() {
                let prefix = &raw[..raw.len() - 1];
                let backslashes = prefix.bytes().rev().take_while(|&byte| byte == b'\\').count();
                if backslashes % 2 == 1 {
                    parts[index] = prefix;
                    suffixes[index] = "x00";
                }
            }
        }
        if suffixes.iter().all(|suffix| suffix.is_empty()) {
            return Str::from_strs_array_in(parts, ctx);
        }
        let capacity = parts
            .iter()
            .zip(suffixes)
            .try_fold(0usize, |length, (part, suffix)| {
                length.checked_add(part.len())?.checked_add(suffix.len())
            })
            .expect("template literal raw text is too long");
        let mut raw = StringBuilder::with_capacity_in(capacity, ctx.allocator());
        for (part, suffix) in parts.into_iter().zip(suffixes) {
            raw.push_str(part);
            raw.push_str(suffix);
        }
        Str::from(raw.into_str())
    }

    /// Join an arbitrary number of untagged template raw text slices in linear time with a single
    /// arena allocation, applying the same boundary-escape rules as [`Self::concat_template_literal_raw`].
    pub(super) fn concat_template_literal_raw_slice<S: AsRef<str>>(
        parts: &[S],
        ctx: &impl GetAllocator<'a>,
    ) -> Str<'a> {
        #[derive(Clone, Copy)]
        enum Tail {
            Other,
            TrailingBackslashesOdd,
            DollarEvenBackslashes,
            NullEscape,
        }

        impl Tail {
            #[inline]
            fn advance(self, part: &str) -> Self {
                let bytes = part.as_bytes();
                let prev_bs_odd = matches!(self, Self::TrailingBackslashesOdd);
                match bytes.last() {
                    Some(b'$') => {
                        let prefix = &bytes[..bytes.len() - 1];
                        let bs = prefix.iter().rev().take_while(|&&b| b == b'\\').count();
                        let bs_odd = (bs % 2 == 1) ^ (bs == prefix.len() && prev_bs_odd);
                        if bs_odd { Self::Other } else { Self::DollarEvenBackslashes }
                    }
                    Some(b'0') => {
                        let prefix = &bytes[..bytes.len() - 1];
                        let bs = prefix.iter().rev().take_while(|&&b| b == b'\\').count();
                        let bs_odd = (bs % 2 == 1) ^ (bs == prefix.len() && prev_bs_odd);
                        if bs_odd { Self::NullEscape } else { Self::Other }
                    }
                    Some(b'\\') => {
                        let bs = bytes.iter().rev().take_while(|&&b| b == b'\\').count();
                        let bs_odd = (bs % 2 == 1) ^ (bs == bytes.len() && prev_bs_odd);
                        if bs_odd { Self::TrailingBackslashesOdd } else { Self::Other }
                    }
                    _ => Self::Other,
                }
            }
        }

        let mut total_len: usize = 0;
        let mut has_boundary_escape = false;
        let mut prev_tail = Tail::Other;

        for part in parts {
            let part = part.as_ref();
            if part.is_empty() {
                continue;
            }
            let first = part.as_bytes()[0];
            let extra = match prev_tail {
                Tail::DollarEvenBackslashes if first == b'{' => 1,
                Tail::NullEscape if first.is_ascii_digit() => 2,
                _ => 0,
            };
            if extra != 0 {
                has_boundary_escape = true;
                total_len =
                    total_len.checked_add(extra).expect("template literal raw text is too long");
            }
            total_len =
                total_len.checked_add(part.len()).expect("template literal raw text is too long");
            prev_tail = prev_tail.advance(part);
        }

        if total_len == 0 {
            return Str::empty();
        }

        let mut raw = StringBuilder::with_capacity_in(total_len, ctx.allocator());
        if !has_boundary_escape {
            for part in parts {
                let part = part.as_ref();
                if !part.is_empty() {
                    raw.push_str(part);
                }
            }
            return Str::from(raw.into_str());
        }

        let mut prev: Option<(&str, Tail)> = None;
        for part in parts {
            let part = part.as_ref();
            if part.is_empty() {
                continue;
            }
            let first = part.as_bytes()[0];
            let next_tail = if let Some((prev_str, prev_tail)) = prev {
                match prev_tail {
                    Tail::DollarEvenBackslashes if first == b'{' => {
                        raw.push_str(prev_str);
                        raw.push('\\');
                    }
                    Tail::NullEscape if first.is_ascii_digit() => {
                        raw.push_str(&prev_str[..prev_str.len() - 1]);
                        raw.push_str("x00");
                    }
                    _ => raw.push_str(prev_str),
                }
                prev_tail.advance(part)
            } else {
                Tail::Other.advance(part)
            };
            prev = Some((part, next_tail));
        }
        if let Some((last_str, _)) = prev {
            raw.push_str(last_str);
        }
        Str::from(raw.into_str())
    }

    /// Characters other than `$` that [`Self::template_literal_raw_pieces`] escapes.
    const TEMPLATE_LITERAL_ESCAPED_CHARS: [char; 12] = [
        '\\', '`', '\r', '\0', '\x07', '\x08', '\x0B', '\x0C', '\x1B', '\u{A0}', '\u{2028}',
        '\u{2029}',
    ];

    /// Escape a string value as template literal raw text.
    /// Raw text is source, so it is escaped as `oxc_codegen` escapes a string literal:
    /// a lone surrogate is written as a `\u` escape, and control and line separator
    /// characters are escaped rather than written raw.
    pub fn escape_string_for_template_literal(value: JSStr<'a>) -> Cow<'a, str> {
        if let Some(s) = value.as_str()
            && !s.contains(Self::TEMPLATE_LITERAL_ESCAPED_CHARS)
            && !s.contains("${")
        {
            return Cow::Borrowed(s);
        }
        let len =
            Self::template_literal_raw_pieces(value).map(Self::template_literal_raw_len).sum();
        let mut raw = String::with_capacity(len);
        for (c, escape) in Self::template_literal_raw_pieces(value) {
            if let Some(escape) = escape {
                raw.push_str(escape);
            } else if let Some(c) = c.to_char() {
                raw.push(c);
            } else {
                let _ = write!(raw, "\\u{:04x}", c.to_u32());
            }
        }
        Cow::Owned(raw)
    }

    /// Return the raw-text length when `value` is printed as a template literal.
    pub fn escaped_template_literal_len(value: JSStr<'a>) -> usize {
        Self::template_literal_raw_pieces(value).map(Self::template_literal_raw_len).sum()
    }

    /// Whether escaping `value` as template literal raw text yields fewer than `limit` bytes.
    /// Stops counting once the length reaches `limit`.
    pub fn is_escaped_template_literal_shorter(value: JSStr<'a>, limit: usize) -> bool {
        Self::template_literal_raw_pieces(value)
            .map(Self::template_literal_raw_len)
            .try_fold(0, |len, piece_len| {
                let len = len + piece_len;
                (len < limit).then_some(len)
            })
            // An empty value skips the closure, so check the limit here too.
            .is_some_and(|len| len < limit)
    }

    /// Each code unit of `value`, with the escape sequence that replaces it in raw text.
    fn template_literal_raw_pieces(
        value: JSStr<'a>,
    ) -> impl Iterator<Item = (JSChar, Option<&'static str>)> + 'a {
        let mut chars = value.chars().peekable();
        std::iter::from_fn(move || {
            let c = chars.next()?;
            let escape = match c.to_char() {
                Some('\\') => Some("\\\\"),
                Some('`') => Some("\\`"),
                Some('\r') => Some("\\r"),
                // A raw NUL truncates the output for consumers that read it as a C string.
                // A digit after `\0` would form a legacy octal escape, which is a syntax error
                // in a template literal, so `\x00` keeps the digit separate.
                Some('\0') => {
                    if chars
                        .peek()
                        .is_some_and(|next| next.to_char().is_some_and(|c| c.is_ascii_digit()))
                    {
                        Some("\\x00")
                    } else {
                        Some("\\0")
                    }
                }
                Some('\x07') => Some("\\x07"),
                Some('\x08') => Some("\\b"),
                Some('\x0B') => Some("\\v"),
                Some('\x0C') => Some("\\f"),
                Some('\x1B') => Some("\\x1B"),
                Some('\u{A0}') => Some("\\xA0"),
                Some('\u{2028}') => Some("\\u2028"),
                Some('\u{2029}') => Some("\\u2029"),
                Some('$') if chars.peek().is_some_and(|&next| next == '{') => Some("\\$"),
                _ => None,
            };
            Some((c, escape))
        })
    }

    /// Byte length of one piece from [`Self::template_literal_raw_pieces`].
    fn template_literal_raw_len((c, escape): (JSChar, Option<&'static str>)) -> usize {
        // A lone surrogate is written as `\uXXXX`.
        escape.map_or_else(|| c.to_char().map_or(6, char::len_utf8), str::len)
    }

    pub fn replace_known_property_access(node: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        // property access should be kept to keep `this` value
        if matches!(
            ctx.parent(),
            Ancestor::CallExpressionCallee(_) | Ancestor::TaggedTemplateExpressionTag(_)
        ) || Self::is_delete_argument(ctx)
        {
            return;
        }

        if let Some(replacement) = Self::try_fold_property_access(node, ctx) {
            ctx.replace_expression(node, replacement);
        }
    }

    fn try_fold_property_access(
        node: &mut Expression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        let span = node.span();
        let member = node.as_member_expression_mut()?;
        if member.optional() {
            return None;
        }
        if matches!(member.object(), Expression::ObjectExpression(_)) {
            return Self::try_fold_object_property_access(member, ctx);
        }
        let (name, object) = match member {
            MemberExpression::StaticMemberExpression(member) => {
                (member.property.name.as_str(), &mut member.object)
            }
            MemberExpression::ComputedMemberExpression(member) => {
                let ComputedMemberExpression { expression, object, .. } = member.as_mut();
                if let Expression::StringLiteral(string) = expression {
                    (string.value.as_str()?, object)
                } else {
                    let index = match expression {
                        Expression::NumericLiteral(number) => number.value.to_integer_index()?,
                        Expression::BigIntLiteral(bigint) if !bigint.is_negative() => {
                            bigint.to_big_int(ctx)?.to_integer_index()?
                        }
                        _ => return None,
                    };
                    return Self::try_fold_integer_index_access(object, index, span, ctx);
                }
            }
            MemberExpression::PrivateFieldExpression(_) => return None,
        };
        match object {
            Expression::Identifier(ident)
                if ident.name == "Number" && ctx.is_global_reference(ident) =>
            {
                Self::try_fold_number_constants(name, span, ctx)
            }
            Expression::RegExpLiteral(regex) if name == "source" => {
                if regex.regex.pattern.pattern.is_none() {
                    let pattern = regex.parse_pattern(ctx.allocator()).ok()?;
                    regex.regex.pattern.pattern = Some(ArenaBox::new_in(pattern, ctx));
                }
                let pattern = regex.regex.pattern.pattern.as_ref()?;
                is_regexp_syntax_supported(
                    pattern,
                    regex.regex.flags.to_inline_string().as_str(),
                    ctx,
                )
                .then(|| Expression::new_string_literal(span, regex.regex.pattern.text, None, ctx))
            }
            _ => None,
        }
    }

    /// replace `Number.*` constants
    fn try_fold_number_constants(
        name: &str,
        span: Span,
        ctx: &TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        let num = |span, value| Expression::new_numeric_literal(span, value, None, ctx);
        let power_of_two = |span, exponent| {
            Expression::new_binary_expression(
                span,
                num(SPAN, 2.0),
                BinaryOperator::Exponential,
                num(SPAN, exponent),
                ctx,
            )
        };
        Some(match name {
            "POSITIVE_INFINITY" => num(span, f64::INFINITY),
            "NEGATIVE_INFINITY" => num(span, f64::NEG_INFINITY),
            "NaN" => ctx.value_to_expr(span, ConstantValue::Number(f64::NAN)),
            "MAX_SAFE_INTEGER" | "MIN_SAFE_INTEGER" => {
                let negative = name == "MIN_SAFE_INTEGER";
                if !ctx.supports_feature(ESFeature::ES2016ExponentiationOperator) {
                    let max = 2.0f64.powi(53) - 1.0;
                    return Some(num(span, if negative { -max } else { max }));
                }
                let max = Expression::new_binary_expression(
                    if negative { SPAN } else { span },
                    power_of_two(SPAN, 53.0),
                    BinaryOperator::Subtraction,
                    num(SPAN, 1.0),
                    ctx,
                );
                if negative {
                    Expression::new_unary_expression(span, UnaryOperator::UnaryNegation, max, ctx)
                } else {
                    max
                }
            }
            "EPSILON" if ctx.supports_feature(ESFeature::ES2016ExponentiationOperator) => {
                power_of_two(span, -52.0)
            }
            _ => return None,
        })
    }

    /// Compress `"abc"[0]` to `"a"` and `[0,1,2][1]` to `1`
    fn try_fold_integer_index_access(
        object: &mut Expression<'a>,
        property: u32,
        span: Span,
        ctx: &TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        let index = property as usize;
        match object {
            Expression::StringLiteral(s) => {
                // An index past the end reads `String.prototype`, which has no index properties.
                let Some(value) = Self::string_code_unit_at(s.value, index, ctx) else {
                    return Some(Expression::new_void_0(span, ctx));
                };
                s.span = span;
                s.value = value;
                s.raw = None;
                Some(object.take_in(ctx))
            }
            Expression::CallExpression(call) => {
                let value = Self::try_fold_string_split_index(call, property, ctx)?;
                Some(Expression::new_string_literal(span, value, None, ctx))
            }
            Expression::ArrayExpression(array_expr) if !array_expr.may_have_side_effects(ctx) => {
                let prefix = array_expr.elements.get(..=index)?;
                if prefix.iter().any(ArrayExpressionElement::is_spread) {
                    return None;
                }
                if matches!(array_expr.elements[index], ArrayExpressionElement::Elision(_)) {
                    return Some(Expression::new_void_0(span, ctx));
                }
                Some(array_expr.elements.swap_remove(index).into_expression())
            }
            _ => None,
        }
    }

    fn try_fold_string_split_index(
        call: &CallExpression<'a>,
        property: u32,
        ctx: &TraverseCtx<'a>,
    ) -> Option<JSStr<'a>> {
        let member = call.callee.as_member_expression()?;
        if call.optional || member.optional() || member.static_property_name()? != "split" {
            return None;
        }
        let Expression::StringLiteral(string) = member.object() else { return None };
        let separator = match call.arguments.as_slice() {
            [] if property == 0 => return Some(string.value),
            [Argument::StringLiteral(separator)] => separator.value,
            [Argument::StringLiteral(separator), Argument::NumericLiteral(limit)]
                if property < limit.value.to_uint_32() =>
            {
                separator.value
            }
            _ => return None,
        };
        let index = property as usize;
        if separator.is_empty() {
            return Self::string_code_unit_at(string.value, index, ctx);
        }
        string.value.as_str()?.split(separator.as_str()?).nth(index).map(JSStr::from)
    }

    fn string_code_unit_at(
        value: JSStr<'a>,
        index: usize,
        ctx: &TraverseCtx<'a>,
    ) -> Option<JSStr<'a>> {
        // std's UTF-8 decoder is faster for ordinary strings.
        let unit = match value.as_str() {
            Some(value) => value.encode_utf16().nth(index),
            None => value.encode_utf16().nth(index),
        }?;
        let mut builder = JSStrBuilder::with_capacity_in(3, ctx);
        builder.push_code_unit(unit);
        Some(builder.into_js_str())
    }

    fn validate_arguments(args: &Arguments, expected_len: usize) -> bool {
        (args.len() == expected_len) && args.iter().all(Argument::is_expression)
    }
}
