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

/// Codegen escapes controls even in raw template text. Count the added bytes
/// before comparing lengths so the first and second minification agree.
pub fn control_escape_overhead(bytes: &[u8], raw: bool) -> usize {
    let mut overhead = 0;
    for (i, &byte) in bytes.iter().enumerate() {
        let extra = match byte {
            b'\t' | b'\n' => continue,
            b'\r' if raw => continue,
            0 if bytes.get(i + 1).is_some_and(u8::is_ascii_digit) => 3,
            0 | 8 | 11 | 12 | b'\r' => 1,
            _ if byte.is_ascii_control() => 3,
            _ => continue,
        };
        overhead += extra;
        if raw {
            // Codegen reuses an unpaired backslash preceding the control.
            let backslashes = bytes[..i].iter().rev().take_while(|&&b| b == b'\\').count();
            overhead -= backslashes % 2;
        }
    }
    overhead
}
