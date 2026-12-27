//! Keywords and reserved words in ECMAScript.
//!
//! ## References
//! - [12.7.2 Keywords and Reserved Words](https://tc39.es/ecma262/#sec-keywords-and-reserved-words)

/// Checks if the given string is a [reserved keyword] or a [global object]
/// (e.g. `NaN`).
///
/// [reserved keyword]: is_reserved_keyword
/// [global object]: is_global_object
#[inline]
pub fn is_reserved_keyword_or_global_object(s: &str) -> bool {
    is_reserved_keyword(s) || is_global_object(s)
}

macro_rules! keyword_set {
    ($(#[$meta:meta])* $name:ident, $check:ident, $($keyword:literal),+ $(,)?) => {
        $(#[$meta])*
        pub const $name: &[&str] = &[$($keyword),+];

        #[doc = concat!("Checks if the given string is in [`", stringify!($name), "`].")]
        #[inline]
        pub fn $check(value: &str) -> bool {
            matches!(value, $($keyword)|+)
        }
    };
}

keyword_set! {
    /// All reserved keywords, including keywords that are contextually disallowed as identifiers.
    ///
    /// Reference: <https://tc39.es/ecma262/#prod-ReservedWord>
    RESERVED_KEYWORDS, is_reserved_keyword,
    // contextually disallowed as identifiers
    "let",
    "static",
    // future reserved keywords
    "implements",
    "interface",
    "package",
    "private",
    "protected",
    "public",
    // reserved word
    "await",
    "break",
    "case",
    "catch",
    "class",
    "const",
    "continue",
    "debugger",
    "default",
    "delete",
    "do",
    "else",
    "enum",
    "export",
    "extends",
    "false",
    "finally",
    "for",
    "function",
    "if",
    "import",
    "in",
    "instanceof",
    "new",
    "null",
    "return",
    "super",
    "switch",
    "this",
    "throw",
    "true",
    "try",
    "typeof",
    "var",
    "void",
    "while",
    "with",
    "yield",
}

keyword_set! {
    /// Value properties of the global object.
    ///
    /// Reference: <https://tc39.es/ecma262/multipage/global-object.html#sec-value-properties-of-the-global-object>
    GLOBAL_OBJECTS, is_global_object,
    "Infinity",
    "NaN",
    "globalThis",
    "undefined",
}
