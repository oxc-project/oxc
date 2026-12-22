//! JS expressions for positions in the buffer.

use std::{borrow::Cow, fmt::Debug};

use crate::utils::format_cow;

/// Byte position expression in generated deserializer JS.
#[derive(Clone, Copy)]
pub(super) enum PosExpr<'a> {
    /// `((pos + offset) | 0)` (or `pos` when `offset == 0`). See [`pos_offset`].
    Offset(u32),
    /// Arbitrary JS expression evaluating to a byte offset.
    Expr(&'a str),
}

impl<'a> PosExpr<'a> {
    /// Generate byte position expression.
    pub fn pos(self) -> Cow<'a, str> {
        match self {
            Self::Offset(offset) => pos_offset(offset),
            Self::Expr(expr) => Cow::Borrowed(expr),
        }
    }

    /// Generate right-shifted index expression for a typed-array view.
    ///
    /// * `Offset(offset)`: folds aligned constant offsets before shifting (e.g. `(pos >> 2) + 2`).
    /// * `Expr(expr)`: `({expr}) >> {shift}`.
    pub fn pos_shifted(self, shift: u32) -> Cow<'static, str> {
        match self {
            Self::Offset(offset) => {
                assert!(
                    offset.is_multiple_of(1 << shift),
                    "Unaligned offset {offset} for shift {shift}",
                );
                pos_offset_shift(offset, shift)
            }
            Self::Expr(expr) => format_cow!("({expr}) >> {shift}"),
        }
    }
}

/// Generate pos offset string.
///
/// * If `offset == 0` -> `pos`.
/// * Otherwise -> `((pos + <offset>) | 0)` (e.g. `((pos + 8) | 0)`).
///
/// `pos` is a position in the buffer, and the offset is the position of a field within a type
/// which is in the buffer. So the addition can't take the position past the end of the buffer,
/// which is less than `2 ** 31`, and the addition can't overflow `int32`.
/// V8 doesn't know that, so TurboFan guards the addition with an overflow check, which deoptimizes
/// if it fails. `| 0` truncates the result to `int32`, so TurboFan emits a plain addition with
/// no check. The addition can't overflow, so `| 0` never changes the result.
///
/// The outer parentheses make the expression safe to use in any context. Code generation removes
/// them where they're not needed.
pub fn pos_offset<O>(offset: O) -> Cow<'static, str>
where
    O: TryInto<u64>,
    <O as TryInto<u64>>::Error: Debug,
{
    let offset = offset.try_into().unwrap();
    if offset == 0 { Cow::Borrowed("pos") } else { format_cow!("((pos + {offset}) | 0)") }
}

/// Generate pos offset and shift string.
///
/// * If `offset == 0` and `shift == 0` -> `pos`.
/// * If `offset == 0` -> `pos >> <shift>` (e.g. `pos >> 2`).
/// * If `shift == 0` -> `((pos + <offset>) | 0)` (e.g. `((pos + 8) | 0)`). See [`pos_offset`].
/// * Otherwise -> `(pos >> <shift>) + <offset shifted>` (e.g. `(pos >> 2) + 2`).
///   No `| 0` is needed here. TurboFan knows `pos >> <shift>` is in range of `int32 >> <shift>`,
///   so adding a small offset can't overflow, and it emits no overflow check.
pub fn pos_offset_shift<O, S>(offset: O, shift: S) -> Cow<'static, str>
where
    O: TryInto<u64>,
    <O as TryInto<u64>>::Error: Debug,
    S: TryInto<u64>,
    <S as TryInto<u64>>::Error: Debug,
{
    let offset = offset.try_into().unwrap();
    let shift = shift.try_into().unwrap();
    match (offset, shift) {
        (0, 0) => Cow::Borrowed("pos"),
        (0, _) => format_cow!("pos >> {shift}"),
        (_, 0) => pos_offset(offset),
        (_, _) => {
            let shifted_offset = offset >> shift;
            format_cow!("(pos >> {shift}) + {shifted_offset}")
        }
    }
}

/// Generate pos32 offset string.
///
/// * If `offset == 0` -> `pos32`.
/// * Otherwise -> `pos32 + <offset>` (e.g. `pos32 + 4`).
pub fn pos32_offset<O>(offset: O) -> Cow<'static, str>
where
    O: TryInto<u64>,
    <O as TryInto<u64>>::Error: Debug,
{
    let offset = offset.try_into().unwrap();
    let offset32 = offset >> 2;
    if offset32 == 0 { Cow::Borrowed("pos32") } else { format_cow!("pos32 + {offset32}") }
}
