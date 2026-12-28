//! JS/TS-specialized impls for [`Formatter`].
//!
//! Because `Formatter` lives in `oxc_formatter_core` we cannot add inherent methods
//! on `Formatter<'_, 'ast, JsFormatContext<'ast>>` directly here (orphan rule). Instead
//! the JS-specific operations are exposed via the [`JsFormatter`] type alias and an
//! extension trait that is blanket-implemented for the alias.

use oxc_formatter_core::{Format, FormatElement, Formatter, GroupId, SourceText};
use oxc_span::{GetSpan, Span};

use crate::source_text::SourceTextExt as _;

use crate::formatter::{
    Comments, JsFormatContext,
    builders::{JoinNodesBuilder, Line, Space},
    comments::CommentSnapshot,
    prelude::{hard_line_break, soft_line_break_or_space, space, token},
};

/// JS/TS-specialized [`Formatter`].
pub type JsFormatter<'buf, 'ast> = Formatter<'buf, 'ast, JsFormatContext<'ast>>;

/// Extension trait that adds JS/TS-specific convenience methods to [`JsFormatter`].
///
/// This is implemented for `Formatter<'buf, 'ast, JsFormatContext<'ast>>`. It exists
/// because `Formatter` is defined in `oxc_formatter_core`, so adding inherent methods
/// here would violate the orphan rule.
pub trait JsFormatterExt<'buf, 'ast> {
    fn source_text(&self) -> SourceText<'ast>;
    fn comments(&self) -> &Comments<'_>;
    fn lines_before(&self, span: Span) -> usize;
    fn group_id(&self, debug_name: &'static str) -> GroupId;
    fn join_nodes_with_soft_line<'fmt>(&'fmt mut self) -> JoinNodesBuilder<'fmt, 'buf, 'ast, Line>;
    fn join_nodes_with_hardline<'fmt>(&'fmt mut self) -> JoinNodesBuilder<'fmt, 'buf, 'ast, Line>;
    fn join_nodes_with_space<'fmt>(&'fmt mut self) -> JoinNodesBuilder<'fmt, 'buf, 'ast, Space>;
    fn speculate_will_break(
        &mut self,
        content: &(impl Format<'ast, JsFormatContext<'ast>> + GetSpan),
    ) -> bool;
    fn format_collapsed(
        &mut self,
        comments: CommentSnapshot,
        content: &impl Format<'ast, JsFormatContext<'ast>>,
    ) -> Option<FormatElement<'ast>>;
}

impl<'buf, 'ast> JsFormatterExt<'buf, 'ast> for Formatter<'buf, 'ast, JsFormatContext<'ast>> {
    /// Returns the source text wrapper.
    #[inline]
    fn source_text(&self) -> SourceText<'ast> {
        self.context().source_text()
    }

    /// Returns the comments from the context.
    #[inline]
    fn comments(&self) -> &Comments<'_> {
        self.context().comments()
    }

    /// Returns the number of line breaks before `span`, counting the leading trivia
    /// of the first not-yet-printed comment. See [`SourceText::get_lines_before`].
    #[inline]
    fn lines_before(&self, span: Span) -> usize {
        self.source_text().get_lines_before(span, self.comments().first_unprinted_span())
    }

    /// Creates a new group id that is unique to this document.
    #[inline]
    fn group_id(&self, debug_name: &'static str) -> GroupId {
        self.state().group_id(debug_name)
    }

    fn join_nodes_with_soft_line<'fmt>(&'fmt mut self) -> JoinNodesBuilder<'fmt, 'buf, 'ast, Line> {
        JoinNodesBuilder::new(soft_line_break_or_space(), false, self)
    }

    fn join_nodes_with_hardline<'fmt>(&'fmt mut self) -> JoinNodesBuilder<'fmt, 'buf, 'ast, Line> {
        JoinNodesBuilder::new(hard_line_break(), true, self)
    }

    fn join_nodes_with_space<'fmt>(&'fmt mut self) -> JoinNodesBuilder<'fmt, 'buf, 'ast, Space> {
        JoinNodesBuilder::new(space(), false, self)
    }

    fn speculate_will_break(
        &mut self,
        content: &(impl Format<'ast, JsFormatContext<'ast>> + GetSpan),
    ) -> bool {
        let snapshot = self.context().comments().snapshot();
        self.context_mut().comments_mut().skip_comments_before(content.span().start);
        let will_break = self.content_will_break(content);
        self.context_mut().comments_mut().restore(snapshot);
        will_break
    }

    /// Formats `content` again, as if no object in it was broken in the source.
    ///
    /// The break behind the `{` of an object may be the last pass's own (`objectWrap: preserve`),
    /// so it decides nothing but how the object prints: a layout around it looks at this instead.
    ///
    /// `comments`: from before `content` was formatted.
    fn format_collapsed(
        &mut self,
        comments: CommentSnapshot,
        content: &impl Format<'ast, JsFormatContext<'ast>>,
    ) -> Option<FormatElement<'ast>> {
        let after = self.context().comments().snapshot();
        self.context_mut().comments_mut().restore(comments);
        let saved = self.context_mut().enter_collapsed();
        let collapsed = self.intern(content);
        self.context_mut().leave_collapsed(saved);
        self.context_mut().comments_mut().restore(after);
        collapsed
    }
}

/// `Format` impl for `&'static str` specialized to `JsFormatContext`.
///
/// Hardcoded to `JsFormatContext` rather than generic over `C` so the blanket
/// `&T where T: Format` doesn't overlap (`str` doesn't impl `Format` for any C).
/// Uses `Token` (not `Text`) so downstream IR transforms (e.g. `sort_imports`)
/// can match on token text shape.
impl<'ast> Format<'ast, JsFormatContext<'ast>> for &'static str {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_, 'ast, JsFormatContext<'ast>>) {
        crate::write!(f, token(self));
    }
}
