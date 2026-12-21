use std::path::PathBuf;

use oxc_data_structures::code_buffer::{DEFAULT_INDENT_WIDTH, IndentChar};

/// Codegen Options.
#[derive(Debug, Clone)]
pub struct CodegenOptions {
    /// Use single quotes instead of double quotes.
    ///
    /// Default is `false`.
    pub single_quote: bool,

    /// Remove whitespace.
    ///
    /// Default is `false`.
    pub minify: bool,

    /// Escape non-ASCII characters in string literals, untagged template literals, regular
    /// expression literals and identifier names.
    ///
    /// Uses `\uXXXX` for characters up to U+FFFF and `\u{...}` for higher code points.
    /// Regular expressions use escaped UTF-16 surrogate pairs for higher code points instead;
    /// escaping changes the observable `RegExp.prototype.source` value.
    ///
    /// Code point escapes (`\u{...}`) require ES2015 or later; this option does not provide
    /// ES5-compatible output.
    ///
    /// Non-ASCII characters are left unescaped in tagged template quasis (whose raw text is
    /// observable), JSX names and text, JSX attribute strings, hashbangs and preserved comments.
    /// JavaScript expressions inside tagged templates and JSX are escaped normally.
    ///
    /// Default is `false`.
    pub ascii_only: bool,

    /// Print comments?
    ///
    /// At present, only some leading comments are preserved.
    ///
    /// Default is [CommentOptions::default].
    pub comments: CommentOptions,

    /// Enable sourcemap.
    ///
    /// The provided path sets the `source` field in the returned sourcemap.
    ///
    /// Default is `None` - no sourcemap is produced.
    pub source_map_path: Option<PathBuf>,

    /// Add scope information to the sourcemap: the `scopes` and `ranges` fields of the
    /// ECMA-426 [Scopes proposal](https://github.com/tc39/ecma426/blob/main/proposals/scopes.md).
    ///
    /// They describe the functions and block scopes of the original source, their names and
    /// variables, and which ranges of the generated code they correspond to, with the name each
    /// variable is printed as. Debuggers use them to show original function names in stack traces
    /// and original variable names, also after mangling.
    ///
    /// Only used if [`Self::source_map_path`] is set.
    ///
    /// Default is `false`.
    pub scopes: bool,

    /// Indentation character.
    ///
    /// Default is [`IndentChar::Tab`].
    pub indent_char: IndentChar,

    /// Number of characters per indentation level.
    ///
    /// Default is `1`.
    pub indent_width: usize,

    /// Initial indentation level for generated code.
    ///
    /// Default is `0`.
    pub initial_indent: u32,
}

impl Default for CodegenOptions {
    fn default() -> Self {
        Self {
            single_quote: false,
            minify: false,
            ascii_only: false,
            comments: CommentOptions::default(),
            source_map_path: None,
            scopes: false,
            indent_char: IndentChar::default(),
            indent_width: DEFAULT_INDENT_WIDTH,
            initial_indent: 0,
        }
    }
}

impl CodegenOptions {
    /// Minify whitespace and remove comments.
    pub fn minify() -> Self {
        Self {
            single_quote: false,
            minify: true,
            ascii_only: false,
            comments: CommentOptions::disabled(),
            source_map_path: None,
            scopes: false,
            indent_char: IndentChar::default(),
            indent_width: DEFAULT_INDENT_WIDTH,
            initial_indent: 0,
        }
    }

    #[inline]
    pub(crate) fn print_normal_comment(&self) -> bool {
        self.comments.normal
    }

    #[inline]
    pub(crate) fn print_legal_comment(&self) -> bool {
        self.comments.legal.is_inline()
    }

    #[inline]
    pub(crate) fn print_jsdoc_comment(&self) -> bool {
        self.comments.jsdoc
    }

    #[inline]
    pub(crate) fn print_annotation_comment(&self) -> bool {
        self.comments.annotation
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Comment Options
pub struct CommentOptions {
    /// Print normal comments that do not have special meanings.
    ///
    /// At present only statement level comments are printed.
    ///
    /// Default is `true`.
    pub normal: bool,

    /// Print jsdoc comments.
    ///
    /// * jsdoc: `/** jsdoc */`
    ///
    /// Default is `true`.
    pub jsdoc: bool,

    /// Print annotation comments.
    ///
    /// * pure: `/* #__PURE__ */` and `/* #__NO_SIDE_EFFECTS__ */`
    /// * webpack: `/* webpackChunkName */`
    /// * vite: `/* @vite-ignore */`
    /// * no inline: `/* @__NOINLINE__ */` and `/* #__NOINLINE__ */`
    /// * property key: `/* @__KEY__ */` and `/* #__KEY__ */`
    /// * coverage: `v8 ignore`, `c8 ignore`, `node:coverage`, `istanbul ignore`
    ///
    /// Default is `true`.
    pub annotation: bool,

    /// Print legal comments.
    ///
    /// * starts with `//!` or `/*!`.
    /// * contains `/* @license */` or `/* @preserve */`
    ///
    /// Default is [`LegalComment::Inline`].
    pub legal: LegalComment,
}

impl Default for CommentOptions {
    fn default() -> Self {
        Self { normal: true, jsdoc: true, annotation: true, legal: LegalComment::default() }
    }
}

impl CommentOptions {
    /// Disable Comments.
    pub fn disabled() -> Self {
        Self { normal: false, jsdoc: false, annotation: false, legal: LegalComment::None }
    }
}

/// Legal comment
///
/// <https://esbuild.github.io/api/#legal-comments>
#[derive(Debug, Clone, Eq, PartialEq, Default)]
pub enum LegalComment {
    /// Do not preserve any legal comments.
    None,
    /// Preserve all legal comments (default).
    #[default]
    Inline,
    /// Move all legal comments to the end of the file.
    Eof,
    /// Return all legal comments and link then to them with a comment to the provided string.
    Linked(String),
    /// Move all legal comments to a .LEGAL.txt file but to not link to them.
    External,
}

impl LegalComment {
    /// Is None.
    pub fn is_none(&self) -> bool {
        *self == Self::None
    }

    /// Is inline mode.
    pub fn is_inline(&self) -> bool {
        *self == Self::Inline
    }

    /// Is EOF mode.
    pub fn is_eof(&self) -> bool {
        *self == Self::Eof
    }
}
