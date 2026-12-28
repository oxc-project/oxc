//! Language-agnostic builders for constructing the formatter IR.
//!
//! These builders are generic over the format context type `C`, so they can be
//! reused by every language-specific formatter (JS/TS, CSS, JSON, ...).

use std::num::NonZeroU8;

use oxc_allocator::ArenaVec;

use crate::{
    Argument, Arguments, Format, FormatContext, FormatElement, FormatOptions, Formatter, GroupId,
    format_element::{
        self, LineMode, PrintMode, TextWidth, ThinStr,
        tag::{self, Condition, DedentMode, GroupMode, LabelId, LineSuffixMode, Tag},
    },
};

use Tag::{
    EndAlign, EndConditionalContent, EndDedent, EndEntry, EndFill, EndGroup, EndIndent,
    EndIndentIfGroupBreaks, EndLabelled, EndLineSuffix, EndPrefix, StartAlign,
    StartConditionalContent, StartDedent, StartEntry, StartFill, StartGroup, StartIndent,
    StartIndentIfGroupBreaks, StartLabelled, StartLineSuffix, StartPrefix,
};

// ---------------------------------------------------------------------------
// Line
// ---------------------------------------------------------------------------

/// A line break that only gets printed if the enclosing `Group` doesn't fit on a single line.
#[inline]
pub const fn soft_line_break() -> Line {
    Line::new(LineMode::Soft)
}

/// A forced line break that is always printed.
///
/// Consecutive hard line breaks print as ONE newline:
/// the printer only emits a newline when the current line holds content,
/// so an element that ends its own line (a line comment, [block_indent]) may be followed by
/// another `hard_line_break` without leaving a blank line.
/// Emitters rely on this instead of tracking "did the previous element already break" (pinned by printer tests).
///
/// NOTE: Prettier's printer does not merge; `apps/oxfmt`'s `prettier_compat` mirrors the rule at the IR <-> Doc boundary.
///
/// Where the newline count IS the content, use [exact_line_breaks] or [literal_line_break] instead.
#[inline]
pub const fn hard_line_break() -> Line {
    Line::new(LineMode::Hard)
}

/// A forced empty line.
///
/// Merges like [hard_line_break] (never more than one blank line in a row),
/// but a preceding `hard_line_break` does not absorb it: the blank line still prints.
#[inline]
pub const fn empty_line() -> Line {
    Line::new(LineMode::Empty)
}

/// A line break if the enclosing `Group` doesn't fit on a single line, a space otherwise.
#[inline]
pub const fn soft_line_break_or_space() -> Line {
    Line::new(LineMode::SoftOrSpace)
}

/// Exactly `count` line breaks (`count >= 1`), exempt from the printer's newline collapsing.
///
/// For blank runs inside verbatim values (block scalars, block strings),
/// where the number of line breaks IS the value and must not be normalized.
/// From a mid-line position the first break ends the current line, leaving `count - 1` blank lines;
/// from the start of a line all `count` breaks become blank lines.
///
/// Unlike [hard_line_break]:
/// - the breaks always print, regardless of the current line or a preceding blank line
/// - consecutive calls accumulate, nothing is collapsed or capped
///
/// The blank lines themselves carry no indention;
/// the NEXT line starts at the current indention (same re-arming as [hard_line_break]).
///
/// # Panics
/// When `count == 0` or `count > u32::MAX`.
/// Both are unreachable from source-derived callers: a source of N bytes cannot hold more than N line breaks,
/// and sources are capped at `u32::MAX` by `oxc_span::Span`.
#[inline]
pub fn exact_line_breaks(count: usize) -> Line {
    let count = u32::try_from(count).expect("line break count must fit in u32");
    let count = std::num::NonZeroU32::new(count).expect("line break count must be >= 1");
    Line::new(LineMode::ExactLineBreaks(count))
}

/// A forced line break that starts the next line at the marked root indention (Prettier's `literalline`).
///
/// Unlike [hard_line_break]:
/// - the pending space after content prints (never dropped)
/// - the newline always prints, and an empty line takes no indention (a blockquote's `>` trimmed)
/// - the next line starts at the [mark_as_root] indention (column 0 when unmarked)
///
/// For verbatim content built line by line (YAML block scalars);
/// a multi-line [text] prints its newlines the same way (see [embedded_root]).
///
/// Known divergences from Prettier, whose literal line writes the root indention at once and trims nothing:
/// - An empty line takes no indention (Prettier's is `  ` in a Markdown list item's `<pre>` block)
/// - A [hard_line_break] right after it prints no newline, as the line is still empty;
///   use [empty_line] for that newline, or [exact_line_breaks] for a precise run
#[inline]
pub const fn literal_line_break() -> Line {
    Line::new(LineMode::Literal)
}

#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Line {
    mode: LineMode,
}

impl Line {
    const fn new(mode: LineMode) -> Self {
        Self { mode }
    }

    /// Prints as a line break but does NOT force enclosing groups to expand
    /// (Prettier's `hardlineWithoutBreakParent`);
    /// pair with an explicit [expand_parent] where propagation IS wanted.
    ///
    /// The primitive for a line break inside conditional content
    /// (see the [if_group_breaks] docs) and for layouts like markdown tables
    /// that break lines without expanding the surrounding structure.
    ///
    /// On [empty_line], the blank line a broken group keeps without expanding it
    /// (Prettier's `softline` after a `line`):
    /// `if_group_breaks(&empty_line().without_expand_parent())`.
    ///
    /// Must only be called on [hard_line_break] or [empty_line] (debug-asserted).
    #[must_use]
    pub const fn without_expand_parent(mut self) -> Self {
        match self.mode {
            LineMode::Hard => self.mode = LineMode::HardWithoutExpand,
            LineMode::Empty => self.mode = LineMode::EmptyWithoutExpand,
            _ => debug_assert!(
                false,
                "without_expand_parent is only valid on hard_line_break() or empty_line()"
            ),
        }
        self
    }
}

impl<C> Format<'_, C> for Line {
    fn fmt(&self, f: &mut Formatter<'_, '_, C>) {
        f.write_element(FormatElement::Line(self.mode));
    }
}

impl std::fmt::Debug for Line {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Line").field(&self.mode).finish()
    }
}

// ---------------------------------------------------------------------------
// FormatWith / FormatOnce — closure adapters
// ---------------------------------------------------------------------------
//
// These adapters live here so every language-specific formatter (JS/TS, JSON,
// CSS, ...) shares one definition and one `Format` impl. Each language exposes
// its own context-bound `format_with` / `format_once` wrapper around
// [`FormatWith::new`] / [`FormatOnce::new`] so closures can have their context
// inferred (a fully-generic constructor here would force every call site to
// annotate its closure parameter with the context type).

/// Adapter implementing [`Format`] for a closure. The closure is invoked every
/// time the value is formatted, so it must be re-entrant.
#[derive(Copy, Clone)]
pub struct FormatWith<T> {
    formatter: T,
}

impl<T> FormatWith<T> {
    /// Wraps `formatter` in a [`FormatWith`]. Typically called by a
    /// language-specific `format_with` helper that pins down the context type.
    #[inline]
    pub const fn new(formatter: T) -> Self {
        Self { formatter }
    }
}

impl<'ast, C, T> Format<'ast, C> for FormatWith<T>
where
    T: Fn(&mut Formatter<'_, 'ast, C>),
{
    #[inline(always)]
    fn fmt(&self, f: &mut Formatter<'_, 'ast, C>) {
        (self.formatter)(f);
    }
}

impl<T> std::fmt::Debug for FormatWith<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("FormatWith").field(&"{{formatter}}").finish()
    }
}

/// Like [`FormatWith`] but consumes the closure on first format. Useful when the
/// closure can't be re-entered (e.g. it captures-by-move).
pub struct FormatOnce<T> {
    formatter: std::cell::Cell<Option<T>>,
}

impl<T> FormatOnce<T> {
    /// Wraps `formatter` in a [`FormatOnce`].
    #[inline]
    pub const fn new(formatter: T) -> Self {
        Self { formatter: std::cell::Cell::new(Some(formatter)) }
    }
}

impl<'ast, C, T> Format<'ast, C> for FormatOnce<T>
where
    T: FnOnce(&mut Formatter<'_, 'ast, C>),
{
    #[inline(always)]
    fn fmt(&self, f: &mut Formatter<'_, 'ast, C>) {
        let formatter = self.formatter.take().expect(
            "Tried to format a `FormatOnce` at least twice. \
             This is not allowed. Use `FormatWith` for re-entrant closures.",
        );
        (formatter)(f);
    }
}

impl<T> std::fmt::Debug for FormatOnce<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("FormatOnce").field(&"{{formatter}}").finish()
    }
}

// ---------------------------------------------------------------------------
// Token
// ---------------------------------------------------------------------------

/// Creates a [`FormatElement::Token`] that gets written as is to the output.
///
/// # SAFETY
///
/// This function is safe to use only if the provided text contains no line breaks, tab characters,
/// or other non-ASCII characters.
#[inline]
pub fn token(text: &'static str) -> Token {
    debug_assert_token_ascii_only_and_no_linebreaks(text);
    Token { text: ThinStr::new(text) }
}

fn debug_assert_token_ascii_only_and_no_linebreaks(text: &str) {
    debug_assert!(
        text.as_bytes().iter().all(|&c| c.is_ascii() && !matches!(c, b'\r' | b'\n' | b'\t')),
        "`FormatElement::Token` can only contain ASCII characters without line breaks or tab characters. Found invalid content: '{text}'"
    );
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Token {
    text: ThinStr<'static>,
}

impl<C> Format<'_, C> for Token {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_, '_, C>) {
        f.write_element(FormatElement::Token { text: self.text });
    }
}

impl std::fmt::Debug for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::write!(f, "Token({})", self.text.as_str())
    }
}

// ---------------------------------------------------------------------------
// Text
// ---------------------------------------------------------------------------

/// Creates a text from a dynamic string and a range of the input source
pub fn text(text: &str) -> Text<'_> {
    debug_assert_no_cr_line_break(text);
    Text { text, width: None, expand_parent: true }
}

/// Creates a text from a dynamic string that contains no tab or line break.
///
/// Those are the characters the width measure handles apart (`TextWidth::from_text`),
/// so its width is the plain display width.
/// Other ASCII whitespace may be in it: a JSX word holds a form feed, which JSX does not split at.
pub fn text_without_whitespace(text: &str) -> Text<'_> {
    debug_assert!(
        text.as_bytes().iter().all(|&b| !matches!(b, b'\t' | b'\n' | b'\r')),
        "The content '{text}' contains a tab or a line break, which text without whitespace must not contain."
    );
    Text { text, width: Some(TextWidth::from_non_whitespace_str(text)), expand_parent: true }
}

#[derive(Eq, PartialEq)]
pub struct Text<'a> {
    #[expect(clippy::struct_field_names)] // Keep the name the same as it is in the original source
    text: &'a str,
    width: Option<TextWidth>,
    expand_parent: bool,
}

impl Text<'_> {
    /// Prints embedded newlines literally but does NOT force enclosing groups to expand
    /// (Prettier's `replaceEndOfLine(..., literallineWithoutBreakParent)`).
    ///
    /// Fits measurement still only counts the first line, and each newline resets the line width.
    #[must_use]
    pub fn without_expand_parent(mut self) -> Self {
        self.expand_parent = false;
        self
    }
}

impl<'a, C> Format<'a, C> for Text<'a>
where
    C: FormatContext,
{
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_, 'a, C>) {
        let width = self
            .width
            .unwrap_or_else(|| TextWidth::from_text(self.text, f.options().indent_width()));
        let width = if self.expand_parent { width } else { width.without_expand_parent() };
        f.write_element(FormatElement::Text { text: ThinStr::new(self.text), width });
    }
}

impl std::fmt::Debug for Text<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::write!(f, "Text({})", self.text)
    }
}

/// Debug assert that the given text contains no `\r` line terminator characters.
//
// `#[inline(always)]` because this is a no-op in release mode
#[inline(always)]
#[expect(clippy::inline_always)]
#[track_caller]
fn debug_assert_no_cr_line_break(text: &str) {
    debug_assert!(
        !text.contains('\r'),
        "The content `{text}` contains an unsupported `\\r` line terminator character but text must only use line feeds `\\n` as line separator. Use `\\n` instead of `\\r` and `\\r\\n` to insert a line break in strings."
    );
}

// ---------------------------------------------------------------------------
// Space / maybe_space
// ---------------------------------------------------------------------------

/// Inserts a single space.
#[inline]
pub const fn space() -> Space {
    Space
}

/// Optionally inserts a single space if the given condition is true.
#[inline]
pub fn maybe_space(should_insert: bool) -> Option<Space> {
    if should_insert { Some(Space) } else { None }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub struct Space;

impl<C> Format<'_, C> for Space {
    fn fmt(&self, f: &mut Formatter<'_, '_, C>) {
        f.write_element(FormatElement::Space);
    }
}

// ---------------------------------------------------------------------------
// LineSuffix
// ---------------------------------------------------------------------------

/// Pushes some content to the end of the current line.
///
/// The content is skipped by the printer's fits measurement (zero width),
/// so the printed line may exceed the print width.
/// Consumer crates rely on this for same-line trailing line comments,
/// which must never cause the preceding group to break;
/// pair with [`expand_parent`] when the suffix must force a structural break instead.
#[inline]
pub fn line_suffix<'a, 'ast, C, Content>(inner: &'a Content) -> LineSuffix<'a, 'ast, C>
where
    Content: Format<'ast, C>,
{
    LineSuffix { content: Argument::new(inner), mode: LineSuffixMode::default() }
}

#[derive(Copy, Clone)]
pub struct LineSuffix<'a, 'ast, C> {
    content: Argument<'a, 'ast, C>,
    mode: LineSuffixMode,
}

impl<C> LineSuffix<'_, '_, C> {
    /// Goes on a line of its own behind a waiting line suffix (`LineSuffixMode::apart`).
    #[must_use]
    pub fn apart(mut self) -> Self {
        self.mode.apart = true;
        self
    }

    /// Prints in place with no line suffix waiting (`LineSuffixMode::in_place`).
    #[must_use]
    pub fn in_place(mut self) -> Self {
        self.mode.in_place = true;
        self
    }
}

impl<'ast, C> Format<'ast, C> for LineSuffix<'_, 'ast, C> {
    fn fmt(&self, f: &mut Formatter<'_, 'ast, C>) {
        f.write_element(FormatElement::Tag(StartLineSuffix(self.mode)));

        let elements_length = f.elements().len();

        Arguments::from(&self.content).fmt(f);

        // The printer counts an empty one as waiting too: a boundary would break the line for nothing
        debug_assert_ne!(
            elements_length,
            f.elements().len(),
            "LineSuffix's content must produce at least one element"
        );

        f.write_element(FormatElement::Tag(EndLineSuffix));
    }
}

impl<C> std::fmt::Debug for LineSuffix<'_, '_, C> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("LineSuffix").field(&"{{content}}").finish()
    }
}

// ---------------------------------------------------------------------------
// LineSuffixBoundary
// ---------------------------------------------------------------------------

/// Inserts a boundary for line suffixes.
///
/// Prevents pending [`line_suffix`]es from moving past this point:
/// the printer flushes them here, inserting a hard line break if needed.
/// In the fits measurement, reaching a boundary while a suffix is pending counts
/// as "does not fit" (the flush would break the line).
pub const fn line_suffix_boundary() -> LineSuffixBoundary {
    LineSuffixBoundary { ends_line: false }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub struct LineSuffixBoundary {
    ends_line: bool,
}

impl LineSuffixBoundary {
    /// What is before it fits where a line suffix waits, as before a hard line break: a group around both breaks.
    /// By default it does not, which breaks a soft line before the boundary instead.
    #[must_use]
    pub const fn ends_line(mut self) -> Self {
        self.ends_line = true;
        self
    }
}

impl<C> Format<'_, C> for LineSuffixBoundary {
    fn fmt(&self, f: &mut Formatter<'_, '_, C>) {
        f.write_element(FormatElement::LineSuffixBoundary { ends_line: self.ends_line });
    }
}

// ---------------------------------------------------------------------------
// FormatLabelled
// ---------------------------------------------------------------------------

/// Marks some content with a label.
#[inline]
pub fn labelled<'a, 'ast, C, Content>(
    label_id: LabelId,
    content: &'a Content,
) -> FormatLabelled<'a, 'ast, C>
where
    Content: Format<'ast, C>,
{
    FormatLabelled { label_id, content: Argument::new(content) }
}

#[derive(Copy, Clone)]
pub struct FormatLabelled<'a, 'ast, C> {
    label_id: LabelId,
    content: Argument<'a, 'ast, C>,
}

impl<'ast, C> Format<'ast, C> for FormatLabelled<'_, 'ast, C> {
    fn fmt(&self, f: &mut Formatter<'_, 'ast, C>) {
        f.write_element(FormatElement::Tag(StartLabelled(self.label_id)));
        Arguments::from(&self.content).fmt(f);
        f.write_element(FormatElement::Tag(EndLabelled));
    }
}

impl<C> std::fmt::Debug for FormatLabelled<'_, '_, C> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Label").field(&self.label_id).field(&"{{content}}").finish()
    }
}

// ---------------------------------------------------------------------------
// Indent
// ---------------------------------------------------------------------------

/// Adds a level of indentation to the given content.
///
/// Indention is a property of the LINE BREAK, not of the content:
/// every line break taken inside `content` starts its line one level deeper, whatever is printed on that line.
/// So `[indent([a, hard_line_break()]), b]` indents `b`, and `[hard_line_break(), indent([b])]` does not indent `b`'s first line.
/// Place the break in the scope whose indention the next line should take (the same holds for `align` and `prefix_align`).
/// This is what lets `group(indent(line))` followed by an opaque `rhs` indent only the first line of `rhs`;
/// a content-scoped rule (Biome re-syncs the pending indention at `EndAlign`) cannot express that, so it is not adopted.
#[inline]
pub fn indent<'a, 'ast, C, Content>(content: &'a Content) -> Indent<'a, 'ast, C>
where
    Content: Format<'ast, C>,
{
    Indent { content: Argument::new(content) }
}

#[derive(Copy, Clone)]
pub struct Indent<'a, 'ast, C> {
    content: Argument<'a, 'ast, C>,
}

impl<'ast, C> Format<'ast, C> for Indent<'_, 'ast, C> {
    fn fmt(&self, f: &mut Formatter<'_, 'ast, C>) {
        f.write_element(FormatElement::Tag(StartIndent));

        let elements_length = f.elements().len();

        Arguments::from(&self.content).fmt(f);

        debug_assert_ne!(
            elements_length,
            f.elements().len(),
            "Indent's content must produce at least one element"
        );

        f.write_element(FormatElement::Tag(EndIndent));
    }
}

impl<C> std::fmt::Debug for Indent<'_, '_, C> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Indent").field(&"{{content}}").finish()
    }
}

// ---------------------------------------------------------------------------
// Dedent
// ---------------------------------------------------------------------------

/// Reduces the indentation for the given content.
#[inline]
pub fn dedent<'ast, C, Content>(content: &Content) -> Dedent<'_, 'ast, C>
where
    Content: Format<'ast, C>,
{
    Dedent { content: Argument::new(content), mode: DedentMode::Level }
}

/// Resets the indention so that the content prints at the [mark_as_root] indention,
/// or at the start of the line when no `mark_as_root` is active (Prettier's `dedentToRoot`).
#[inline]
pub fn dedent_to_root<'ast, C, Content>(content: &Content) -> Dedent<'_, 'ast, C>
where
    Content: Format<'ast, C>,
{
    Dedent { content: Argument::new(content), mode: DedentMode::Root }
}

/// Marks the current indention as the root that [literal_line_break] and [dedent_to_root]
/// inside `content` return to (Prettier's `markAsRoot`).
///
/// Without an enclosing `mark_as_root`, the root is column 0.
/// e.g. YAML block scalars wrap each line boundary in `mark_as_root(&literal_line_break())`
/// so continuation lines keep the block's base indention.
#[inline]
pub fn mark_as_root<'ast, C, Content>(content: &Content) -> MarkAsRoot<'_, 'ast, C>
where
    Content: Format<'ast, C>,
{
    MarkAsRoot { content: Argument::new(content), embedded: false }
}

/// A [mark_as_root] for another language's IR embedded in `content` (a Markdown code block's, a `markdown` template's, a `<script type="text/markdown">` body's).
///
/// The child's column 0 is this indention, so a newline inside a `Text` resumes here
/// (Prettier's `markAsRoot` around `replaceEndOfLine(doc)`).
/// A blank line inside the `Text` takes no indention, as after any literal line.
///
/// Only for a child whose source text is relative to this column,
/// i.e. the host strips the embedding's indentation before dispatching (a code block's fence, a `markdown` template's or a `<script>` body's common indentation).
/// A child given its text with the absolute indentation (`css` / `html` templates) must not be wrapped:
/// its `Text` already carries those columns, and resuming here would add the indention on every pass.
///
/// - Outside one, a newline inside a `Text` prints as is (column 0)
/// - The `Text` stays one element, so a `text(..).without_expand_parent()` still expands nothing
/// - A `mark_as_root` the child opens moves only where its [literal_line_break] and [dedent_to_root] return,
///   its `Text` newlines still resume here (Prettier's markdown roots only the embedding)
/// - A nested `embedded_root` takes over
/// - IR a host splices into the child is no child IR: it resolves against the host's roots ([host_frame], [host_part])
#[inline]
pub fn embedded_root<'ast, C, Content>(content: &Content) -> MarkAsRoot<'_, 'ast, C>
where
    Content: Format<'ast, C>,
{
    MarkAsRoot { content: Argument::new(content), embedded: true }
}

#[derive(Copy, Clone)]
pub struct MarkAsRoot<'a, 'ast, C> {
    content: Argument<'a, 'ast, C>,
    embedded: bool,
}

impl<'ast, C> Format<'ast, C> for MarkAsRoot<'_, 'ast, C> {
    fn fmt(&self, f: &mut Formatter<'_, 'ast, C>) {
        f.write_element(FormatElement::Tag(Tag::StartMarkAsRoot(self.embedded)));
        Arguments::from(&self.content).fmt(f);
        f.write_element(FormatElement::Tag(Tag::EndMarkAsRoot));
    }
}

impl<C> std::fmt::Debug for MarkAsRoot<'_, '_, C> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("MarkAsRoot").field(&"{{content}}").finish()
    }
}

/// Where a host writes a child's IR that it splices pieces of its own IR into ([host_part]):
/// the roots in effect here are the host's, which those pieces resolve against.
///
/// A child's roots (a Markdown code block's `embedded_root`, a list item's `mark_as_root`)
/// are where the CHILD's `Text` newlines, literal lines and [dedent_to_root] return;
/// a spliced piece is host IR (an html-in-js `${}`), which means the host's columns, so it must not resolve against them.
///
/// - Written outside every root the host adds around the child itself (its own `embedded_root`)
/// - Keyed by the session's dispatch depth, so the host's pieces find it through the frames of hosts nested in between
///   (a placeholder passed on into a grandchild, an html-in-js template in a code block of the child)
/// - Changes nothing by itself
#[inline]
pub fn host_frame<'ast, C, Content>(content: &Content) -> HostScope<'_, 'ast, C>
where
    Content: Format<'ast, C>,
{
    HostScope { content: Argument::new(content), part: false }
}

/// A piece of host IR spliced into a child's IR (an html-in-js `${}`, css-in-js's, a `preformatted` slice):
/// it resolves against the roots of the host's innermost [host_frame], not the child's.
///
/// - The mark root and the text root return to the frame's: the piece's `Text` newlines, literal lines and [dedent_to_root]
///   go where they would in the host
/// - The indention stays the child's, so the piece's own line breaks indent where it sits,
///   but a prefix the child opened since the frame (a blockquote's `> `) prints as spaces of its width:
///   the piece's lines are the host's code, not the child's content
/// - Roots opened inside the piece nest as usual
/// - Without the host's frame (a piece in a line suffix printed after it), the piece resolves where it is, as plain IR
/// - Keyed by the session's dispatch depth (see [host_frame])
#[inline]
pub fn host_part<'ast, C, Content>(content: &Content) -> HostScope<'_, 'ast, C>
where
    Content: Format<'ast, C>,
{
    HostScope { content: Argument::new(content), part: true }
}

#[derive(Copy, Clone)]
pub struct HostScope<'a, 'ast, C> {
    content: Argument<'a, 'ast, C>,
    part: bool,
}

impl<'ast, C> Format<'ast, C> for HostScope<'_, 'ast, C> {
    fn fmt(&self, f: &mut Formatter<'_, 'ast, C>) {
        let depth = f.session().dispatch_depth();
        let (start, end) = if self.part {
            (Tag::StartHostPart(depth), Tag::EndHostPart)
        } else {
            (Tag::StartHostFrame(depth), Tag::EndHostFrame)
        };
        f.write_element(FormatElement::Tag(start));
        Arguments::from(&self.content).fmt(f);
        f.write_element(FormatElement::Tag(end));
    }
}

impl<C> std::fmt::Debug for HostScope<'_, '_, C> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple(if self.part { "HostPart" } else { "HostFrame" })
            .field(&"{{content}}")
            .finish()
    }
}

#[derive(Copy, Clone)]
pub struct Dedent<'a, 'ast, C> {
    content: Argument<'a, 'ast, C>,
    mode: DedentMode,
}

impl<'ast, C> Format<'ast, C> for Dedent<'_, 'ast, C> {
    fn fmt(&self, f: &mut Formatter<'_, 'ast, C>) {
        f.write_element(FormatElement::Tag(StartDedent(self.mode)));
        Arguments::from(&self.content).fmt(f);
        f.write_element(FormatElement::Tag(EndDedent(self.mode)));
    }
}

impl<C> std::fmt::Debug for Dedent<'_, '_, C> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Dedent").field(&"{{content}}").finish()
    }
}

// ---------------------------------------------------------------------------
// Align
// ---------------------------------------------------------------------------

/// Aligns its content by indenting the content by `count` spaces.
///
/// Like [indent], this applies to the line breaks taken inside `content`, not to the content itself.
///
/// A `count` of `0` writes the content as-is:
/// no align frame is pushed, so it neither measures nor turns into a tab when the indent style is tabs.
/// `count` is often computed (a column difference, the indent width, which may be `0`),
/// and every such caller would otherwise need the same guard.
pub fn align<'ast, C, Content>(count: u8, content: &Content) -> Align<'_, 'ast, C>
where
    Content: Format<'ast, C>,
{
    Align { count: NonZeroU8::new(count), content: Argument::new(content) }
}

#[derive(Copy, Clone)]
pub struct Align<'a, 'ast, C> {
    /// `None`: zero-width, no frame.
    count: Option<NonZeroU8>,
    content: Argument<'a, 'ast, C>,
}

impl<'ast, C> Format<'ast, C> for Align<'_, 'ast, C> {
    fn fmt(&self, f: &mut Formatter<'_, 'ast, C>) {
        let Some(count) = self.count else {
            return Arguments::from(&self.content).fmt(f);
        };
        f.write_element(FormatElement::Tag(StartAlign(tag::Align(count))));
        Arguments::from(&self.content).fmt(f);
        f.write_element(FormatElement::Tag(EndAlign));
    }
}

impl<C> std::fmt::Debug for Align<'_, '_, C> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Align")
            .field("count", &self.count)
            .field("content", &"{{content}}")
            .finish()
    }
}

// ---------------------------------------------------------------------------
// PrefixAlign
// ---------------------------------------------------------------------------

/// Prints `prefix` after the indention on every line break inside `content`.
///
/// Prettier's `align("> ", doc)`: a markdown blockquote, a JSDoc `* `.
/// `prefix_align(&"> ", &body)`: see [tag::Prefix] for the double reference.
///
/// Like [indent], this applies to the line breaks taken inside `content`:
/// a break as the last element puts the prefix before whatever follows the tag,
/// and a blank line meant to END the prefixed block has to sit outside the tag
/// (`[prefix_align(&"> ", ..), empty_line(), b]`, not inside it).
/// Inside the prefix, `indent` / `align` add to the right of it,
/// so `prefix_align(&"> ", indent(..))` prints `>   x`
/// while `align(2, prefix_align(&"> ", ..))` prints `  > x`.
/// A blank line inside prints the prefixes up to the last visible one with its trailing whitespace trimmed (`>`),
/// as Prettier's end-of-line trimming leaves them.
#[inline]
pub fn prefix_align<'a, 'ast, C, Content>(
    prefix: &'static &'static str,
    content: &'a Content,
) -> PrefixAlign<'a, 'ast, C>
where
    Content: Format<'ast, C>,
{
    PrefixAlign {
        prefix: PrefixKind::Token(tag::Prefix::new(prefix)),
        content: Argument::new(content),
    }
}

/// Aligns `content` by `count` spaces that stay spaces under `useTabs`.
///
/// Unlike [align], whose spaces become a tab when an `indent` or a prefix follows them in tab mode
/// (Prettier's number align), these columns are syntax:
/// a markdown container's content column, whose width the next parse counts (a tab is up to 4 columns).
/// An `indent` inside adds to the right of them (`␣␣\t`), like [prefix_align].
/// `0` aligns nothing.
#[inline]
pub fn space_align<'a, 'ast, C, Content>(
    count: usize,
    content: &'a Content,
) -> PrefixAlign<'a, 'ast, C>
where
    Content: Format<'ast, C>,
{
    PrefixAlign { prefix: PrefixKind::Spaces(count), content: Argument::new(content) }
}

#[derive(Copy, Clone, Debug)]
enum PrefixKind {
    Token(tag::Prefix),
    Spaces(usize),
}

#[derive(Copy, Clone)]
pub struct PrefixAlign<'a, 'ast, C> {
    prefix: PrefixKind,
    content: Argument<'a, 'ast, C>,
}

impl<'ast, C> Format<'ast, C> for PrefixAlign<'_, 'ast, C> {
    fn fmt(&self, f: &mut Formatter<'_, 'ast, C>) {
        let prefixes: &mut dyn ExactSizeIterator<Item = tag::Prefix> = match self.prefix {
            PrefixKind::Token(prefix) => &mut std::iter::once(prefix),
            PrefixKind::Spaces(count) => &mut tag::Prefix::spaces(count),
        };
        let depth = prefixes.len();
        for prefix in prefixes {
            f.write_element(FormatElement::Tag(StartPrefix(prefix)));
        }
        Arguments::from(&self.content).fmt(f);
        for _ in 0..depth {
            f.write_element(FormatElement::Tag(EndPrefix));
        }
    }
}

impl<C> std::fmt::Debug for PrefixAlign<'_, '_, C> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrefixAlign")
            .field("prefix", &self.prefix)
            .field("content", &"{{content}}")
            .finish()
    }
}

// ---------------------------------------------------------------------------
// BlockIndent
// ---------------------------------------------------------------------------

/// Inserts a hard line break before and after the content and increases the indention level by one.
#[inline]
pub fn block_indent<'ast, C>(content: &impl Format<'ast, C>) -> BlockIndent<'_, 'ast, C> {
    BlockIndent { content: Argument::new(content), mode: IndentMode::Block }
}

/// Indents the content by inserting a line break before and after the content and increasing
/// the indention level for the content by one if the enclosing group doesn't fit on a single line.
#[inline]
pub fn soft_block_indent<'ast, C>(content: &impl Format<'ast, C>) -> BlockIndent<'_, 'ast, C> {
    BlockIndent { content: Argument::new(content), mode: IndentMode::Soft }
}

/// Conditionally adds spaces around the content if its enclosing group fits within a single line.
pub fn soft_block_indent_with_maybe_space<'ast, C>(
    content: &impl Format<'ast, C>,
    should_add_space: bool,
) -> BlockIndent<'_, 'ast, C> {
    if should_add_space { soft_space_or_block_indent(content) } else { soft_block_indent(content) }
}

/// If the enclosing `Group` doesn't fit on a single line, inserts a line break and indent.
/// Otherwise, just inserts a space.
#[inline]
pub fn soft_line_indent_or_space<'ast, C>(
    content: &impl Format<'ast, C>,
) -> BlockIndent<'_, 'ast, C> {
    BlockIndent { content: Argument::new(content), mode: IndentMode::SoftLineOrSpace }
}

/// Adds spaces around the content if its enclosing group fits on a line, otherwise indents the content and separates it by line breaks.
pub fn soft_space_or_block_indent<'ast, C>(
    content: &impl Format<'ast, C>,
) -> BlockIndent<'_, 'ast, C> {
    BlockIndent { content: Argument::new(content), mode: IndentMode::SoftSpace }
}

#[derive(Copy, Clone)]
pub struct BlockIndent<'fmt, 'ast, C> {
    content: Argument<'fmt, 'ast, C>,
    mode: IndentMode,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum IndentMode {
    Soft,
    Block,
    SoftSpace,
    SoftLineOrSpace,
}

impl<'ast, C> Format<'ast, C> for BlockIndent<'_, 'ast, C> {
    fn fmt(&self, f: &mut Formatter<'_, 'ast, C>) {
        f.write_element(FormatElement::Tag(StartIndent));

        match self.mode {
            IndentMode::Soft => {
                let line = soft_line_break();
                line.fmt(f);
            }
            IndentMode::Block => {
                let line = hard_line_break();
                line.fmt(f);
            }
            IndentMode::SoftLineOrSpace | IndentMode::SoftSpace => {
                let line = soft_line_break_or_space();
                line.fmt(f);
            }
        }

        let elements_length = f.elements().len();

        Arguments::from(&self.content).fmt(f);

        debug_assert_ne!(
            elements_length,
            f.elements().len(),
            "BlockIndent's content must produce at least one element"
        );

        f.write_element(FormatElement::Tag(EndIndent));

        match self.mode {
            IndentMode::Soft => {
                let line = soft_line_break();
                line.fmt(f);
            }
            IndentMode::Block => {
                let line = hard_line_break();
                line.fmt(f);
            }
            IndentMode::SoftSpace => {
                let line = soft_line_break_or_space();
                line.fmt(f);
            }
            IndentMode::SoftLineOrSpace => (),
        }
    }
}

impl<C> std::fmt::Debug for BlockIndent<'_, '_, C> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match self.mode {
            IndentMode::Soft => "SoftBlockIndent",
            IndentMode::Block => "HardBlockIndent",
            IndentMode::SoftLineOrSpace => "SoftLineIndentOrSpace",
            IndentMode::SoftSpace => "SoftSpaceBlockIndent",
        };

        f.debug_tuple(name).field(&"{{content}}").finish()
    }
}

// ---------------------------------------------------------------------------
// Group
// ---------------------------------------------------------------------------

/// Creates a logical `Group` around the content.
#[inline]
pub fn group<'ast, C>(content: &impl Format<'ast, C>) -> Group<'_, 'ast, C> {
    Group {
        content: Argument::new(content),
        group_id: None,
        mode: GroupMode::Flat,
        stays_broken: false,
    }
}

#[derive(Copy, Clone)]
pub struct Group<'fmt, 'ast, C> {
    content: Argument<'fmt, 'ast, C>,
    #[expect(clippy::struct_field_names)] // Keep the name the same as it is in the original source
    group_id: Option<GroupId>,
    mode: GroupMode,
    stays_broken: bool,
}

impl<C> Group<'_, '_, C> {
    #[must_use]
    pub fn with_group_id(mut self, group_id: Option<GroupId>) -> Self {
        self.group_id = group_id;
        self
    }

    /// Changes the [PrintMode] of the group from `Flat` to `Expanded`.
    #[must_use]
    pub fn should_expand(mut self, should_expand: bool) -> Self {
        self.mode = if should_expand { GroupMode::Expand } else { GroupMode::Flat };
        self
    }

    /// Marks a group that prints expanded on the next pass once it does on this one,
    /// as the line break it prints is read back from the source.
    #[must_use]
    pub fn stays_broken(mut self, stays_broken: bool) -> Self {
        self.stays_broken = stays_broken;
        self
    }

    /// Expands the group, and makes the [`BestFitting`] variant that is this group a trial:
    /// it is printed instead of measured, and rolled back for the next variant
    /// if a group that [`Self::stays_broken`] breaks in it, as the next pass would give this layout up.
    ///
    /// A nested trial given up gives up the one around it too, without its other variants: they would break the group again,
    /// and printing them per level would be exponential.
    #[must_use]
    pub fn trial(mut self) -> Self {
        self.mode = GroupMode::Trial;
        self
    }
}

impl<'ast, C> Format<'ast, C> for Group<'_, 'ast, C> {
    fn fmt(&self, f: &mut Formatter<'_, 'ast, C>) {
        f.write_element(FormatElement::Tag(StartGroup(
            tag::Group::new()
                .with_id(self.group_id)
                .with_mode(self.mode)
                .with_stays_broken(self.stays_broken),
        )));

        Arguments::from(&self.content).fmt(f);

        f.write_element(FormatElement::Tag(EndGroup));
    }
}

impl<C> std::fmt::Debug for Group<'_, '_, C> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GroupElements")
            .field("group_id", &self.group_id)
            .field("mode", &self.mode)
            .field("stays_broken", &self.stays_broken)
            .field("content", &"{{content}}")
            .finish()
    }
}

// ---------------------------------------------------------------------------
// ExpandParent
// ---------------------------------------------------------------------------

/// IR element that forces the parent group to print in expanded mode.
pub const fn expand_parent() -> ExpandParent {
    ExpandParent
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub struct ExpandParent;

impl<C> Format<'_, C> for ExpandParent {
    fn fmt(&self, f: &mut Formatter<'_, '_, C>) {
        f.write_element(FormatElement::ExpandParent);
    }
}

// ---------------------------------------------------------------------------
// IfGroupBreaks
// ---------------------------------------------------------------------------

/// Adds a conditional content that is emitted only if it isn't inside an enclosing `Group` that
/// is printed on a single line.
///
/// NOTE: A conditional tag is NOT an expansion boundary.
/// An expanding element inside the content (a hard line break above all) expands
/// the enclosing groups (the printer's group analysis, `format_element/flat.rs`) even when the branch is never printed.
///
/// Prettier's `ifBreak` bodies don't have this problem only because they typically sit inside a `conditionalGroup`,
/// whose boundary swallows the propagation;
/// a 1:1 port of `ifBreak(...hardline...)` here silently breaks every group around it.
/// For a line break inside the body use [`hard_line_break().without_expand_parent()`](Line::without_expand_parent),
/// keeping a plain [hard_line_break] only when every enclosing group must break whenever this construct is emitted at all.
#[inline]
pub fn if_group_breaks<'ast, C, Content>(content: &Content) -> IfGroupBreaks<'_, 'ast, C>
where
    Content: Format<'ast, C>,
{
    IfGroupBreaks { content: Argument::new(content), group_id: None, mode: PrintMode::Expanded }
}

/// Adds a conditional content specific for `Group`s that fit on a single line.
#[inline]
pub fn if_group_fits_on_line<'ast, C, Content>(flat_content: &Content) -> IfGroupBreaks<'_, 'ast, C>
where
    Content: Format<'ast, C>,
{
    IfGroupBreaks { mode: PrintMode::Flat, group_id: None, content: Argument::new(flat_content) }
}

#[derive(Copy, Clone)]
pub struct IfGroupBreaks<'a, 'ast, C> {
    content: Argument<'a, 'ast, C>,
    group_id: Option<GroupId>,
    mode: PrintMode,
}

impl<C> IfGroupBreaks<'_, '_, C> {
    /// Inserts some content that the printer only prints if the group with the specified `group_id`
    /// is printed in multiline mode.
    #[must_use]
    pub fn with_group_id(mut self, group_id: Option<GroupId>) -> Self {
        self.group_id = group_id;
        self
    }
}

impl<'ast, C> Format<'ast, C> for IfGroupBreaks<'_, 'ast, C> {
    fn fmt(&self, f: &mut Formatter<'_, 'ast, C>) {
        f.write_element(FormatElement::Tag(StartConditionalContent(
            Condition::new(self.mode).with_group_id(self.group_id),
        )));
        self.content.fmt(f);
        f.write_element(FormatElement::Tag(EndConditionalContent));
    }
}

impl<C> std::fmt::Debug for IfGroupBreaks<'_, '_, C> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match self.mode {
            PrintMode::Flat => "IfGroupFitsOnLine",
            PrintMode::Expanded => "IfGroupBreaks",
        };

        f.debug_struct(name)
            .field("group_id", &self.group_id)
            .field("content", &"{{content}}")
            .finish()
    }
}

// ---------------------------------------------------------------------------
// IndentIfGroupBreaks
// ---------------------------------------------------------------------------

/// Increases the indent level by one if the group with the specified id breaks.
#[inline]
pub fn indent_if_group_breaks<'a, 'ast, C, Content>(
    content: &'a Content,
    group_id: GroupId,
) -> IndentIfGroupBreaks<'a, 'ast, C>
where
    Content: Format<'ast, C>,
{
    IndentIfGroupBreaks { group_id, content: Argument::new(content) }
}

#[derive(Copy, Clone)]
pub struct IndentIfGroupBreaks<'a, 'ast, C> {
    content: Argument<'a, 'ast, C>,
    group_id: GroupId,
}

impl<'ast, C> Format<'ast, C> for IndentIfGroupBreaks<'_, 'ast, C> {
    fn fmt(&self, f: &mut Formatter<'_, 'ast, C>) {
        f.write_element(FormatElement::Tag(StartIndentIfGroupBreaks(self.group_id)));
        Arguments::from(&self.content).fmt(f);
        f.write_element(FormatElement::Tag(EndIndentIfGroupBreaks(self.group_id)));
    }
}

impl<C> std::fmt::Debug for IndentIfGroupBreaks<'_, '_, C> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("IndentIfGroupBreaks")
            .field("group_id", &self.group_id)
            .field("content", &"{{content}}")
            .finish()
    }
}

// ---------------------------------------------------------------------------
// BestFitting
// ---------------------------------------------------------------------------

/// The first variant is the most flat, and the last is the most expanded variant.
/// See [`crate::best_fitting!`] macro for a more in-detail documentation
#[derive(Copy, Clone)]
pub struct BestFitting<'fmt, 'ast, C> {
    variants: Arguments<'fmt, 'ast, C>,
}

impl<'fmt, 'ast, C> BestFitting<'fmt, 'ast, C> {
    /// Creates a new best fitting IR with the given variants. The method itself isn't unsafe
    /// but it is to discourage people from using it because the printer will panic if
    /// the slice doesn't contain at least the least and most expanded variants.
    ///
    /// You're looking for a way to create a `BestFitting` object, use the `best_fitting![least_expanded, most_expanded]` macro.
    ///
    /// ## Safety
    /// The slice must contain at least two variants.
    #[doc(hidden)]
    pub fn from_arguments_unchecked(variants: Arguments<'fmt, 'ast, C>) -> Self {
        assert!(
            variants.0.len() >= 2,
            "Requires at least the least expanded and most expanded variants"
        );

        Self { variants }
    }
}

/// Stages one [`BestFitting`] variant and moves it into the arena exactly-sized.
///
/// This is the single place encoding the variant shape the printer's [`format_element::BestFittingElement`] relies on:
/// an entry-tag-wrapped, exactly-sized arena slice.
pub fn best_fitting_variant<'ast, C>(
    f: &mut Formatter<'_, 'ast, C>,
    content: impl FnOnce(&mut Formatter<'_, 'ast, C>),
) -> &'ast [FormatElement<'ast>] {
    f.format_to_vec(|f| {
        f.write_element(FormatElement::Tag(StartEntry));
        content(f);
        f.write_element(FormatElement::Tag(EndEntry));
    })
    .into_arena_slice()
}

impl<'ast, C> Format<'ast, C> for BestFitting<'_, 'ast, C> {
    fn fmt(&self, f: &mut Formatter<'_, 'ast, C>) {
        let variants = self.variants.items();

        let mut formatted_variants = Vec::with_capacity(variants.len());

        for variant in variants {
            formatted_variants.push(best_fitting_variant(f, |buffer| {
                buffer.write_fmt(Arguments::from(variant));
            }));
        }

        let formatted_variants = ArenaVec::from_iter_in(formatted_variants, f);

        // SAFETY: The constructor guarantees that there are always at least two variants. It's, therefore,
        // safe to call into the unsafe `from_vec_unchecked` function
        let element = unsafe {
            FormatElement::BestFitting(format_element::BestFittingElement::from_vec_unchecked(
                formatted_variants,
            ))
        };

        f.write_element(element);
    }
}

// ---------------------------------------------------------------------------
// JoinBuilder
// ---------------------------------------------------------------------------

/// Builder to join together a sequence of content.
/// See [Formatter::join]
#[must_use = "must eventually call `finish()` on Format builders"]
pub struct JoinBuilder<'fmt, 'buf, 'ast, Separator, C> {
    pub(crate) fmt: &'fmt mut Formatter<'buf, 'ast, C>,
    with: Option<Separator>,
    has_elements: bool,
}

impl<'fmt, 'buf, 'ast, Separator, C> JoinBuilder<'fmt, 'buf, 'ast, Separator, C>
where
    Separator: Format<'ast, C>,
{
    /// Creates a new instance that joins the elements without a separator
    pub fn new(fmt: &'fmt mut Formatter<'buf, 'ast, C>) -> Self {
        Self { fmt, has_elements: false, with: None }
    }

    /// Creates a new instance that prints the passed separator between every two entries.
    pub fn with_separator(fmt: &'fmt mut Formatter<'buf, 'ast, C>, with: Separator) -> Self {
        Self { fmt, has_elements: false, with: Some(with) }
    }

    /// Adds a new entry to the join output.
    pub fn entry(&mut self, entry: &dyn Format<'ast, C>) -> &mut Self {
        if let Some(with) = &self.with
            && self.has_elements
        {
            with.fmt(self.fmt);
        }
        self.has_elements = true;

        entry.fmt(self.fmt);

        self
    }

    /// Adds the contents of an iterator of entries to the join output.
    pub fn entries<F, I>(&mut self, entries: I) -> &mut Self
    where
        F: Format<'ast, C>,
        I: IntoIterator<Item = F>,
    {
        for entry in entries {
            self.entry(&entry);
        }

        self
    }

    #[expect(clippy::unused_self)]
    pub fn finish(self) {}
}

// ---------------------------------------------------------------------------
// FillBuilder
// ---------------------------------------------------------------------------

/// Builder to fill as many elements as possible on a single line.
#[must_use = "must eventually call `finish()` on Format builders"]
pub struct FillBuilder<'fmt, 'buf, 'ast, C> {
    fmt: &'fmt mut Formatter<'buf, 'ast, C>,
    empty: bool,
}

impl<'fmt, 'buf, 'ast, C> FillBuilder<'fmt, 'buf, 'ast, C> {
    pub fn new(fmt: &'fmt mut Formatter<'buf, 'ast, C>) -> Self {
        fmt.write_element(FormatElement::Tag(StartFill));

        Self { fmt, empty: true }
    }

    /// Adds entries with the same separator between each pair.
    pub fn entries<F, I>(&mut self, separator: &dyn Format<'ast, C>, entries: I) -> &mut Self
    where
        F: Format<'ast, C>,
        I: IntoIterator<Item = F>,
    {
        for entry in entries {
            self.entry(separator, &entry);
        }
        self
    }

    /// Adds a new entry to the fill output. The `separator` isn't written if this is the first element in the list.
    pub fn entry(
        &mut self,
        separator: &dyn Format<'ast, C>,
        entry: &dyn Format<'ast, C>,
    ) -> &mut Self {
        if self.empty {
            self.empty = false;
        } else {
            self.fmt.write_element(FormatElement::Tag(StartEntry));
            separator.fmt(self.fmt);
            self.fmt.write_element(FormatElement::Tag(EndEntry));
        }

        self.fmt.write_element(FormatElement::Tag(StartEntry));
        entry.fmt(self.fmt);
        self.fmt.write_element(FormatElement::Tag(EndEntry));

        self
    }

    /// Finishes the output and returns any error encountered
    pub fn finish(&mut self) {
        self.fmt.write_element(FormatElement::Tag(EndFill));
    }
}
