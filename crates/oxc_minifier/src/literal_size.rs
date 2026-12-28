//! Estimated byte lengths of minified literals.

use oxc_ecmascript::{constant_evaluation::ConstantValue, with_number_literal};

pub const BOOLEAN: usize = "!0".len();
pub const NULL: usize = "null".len();

pub fn finite_number(value: f64) -> Option<usize> {
    value
        .is_finite()
        .then(|| usize::from(value.is_sign_negative()) + with_number_literal(value.abs(), str::len))
}

/// A conservative bound for constant substitution. Strings may need escaping
/// and non-finite numbers may print as expressions.
pub fn constant_upper_bound(constant: &ConstantValue<'_>) -> Option<usize> {
    match constant {
        ConstantValue::Number(value) if value.is_nan() => Some(3),
        ConstantValue::Number(value) if value.is_infinite() => Some(6),
        ConstantValue::Number(value) => finite_number(*value),
        ConstantValue::String(s) => {
            let chars = s.as_str()?.chars().map(|c| match c {
                '\\' | '\'' | '"' | '`' | '$' => 2,
                ' '..='~' => 1,
                // `\uXXXX` for each UTF-16 code unit at most.
                _ => 6 * c.len_utf16(),
            });
            Some(2 + chars.sum::<usize>())
        }
        ConstantValue::Boolean(_) => Some(BOOLEAN),
        ConstantValue::Null => Some(NULL),
        ConstantValue::Undefined => Some("void 0".len()),
        ConstantValue::BigInt(_) => None,
    }
}
