use std::cell::{Cell, RefCell};

use smallvec::SmallVec;

use oxc_ast::ast::Expression;
use oxc_span::GetSpan;

use super::chain_member::ChainMember;
use crate::{
    ast_nodes::AstNodes,
    formatter::{
        JsFormatter, comments::CommentSnapshot, prelude::*, trivia::FormatTrailingComments,
    },
    write,
};

/// Sized for the common cases: `a.b()` (3 members) and `a.b.c()` (4).
/// Longer chains spill to the heap, same as `Vec` did before.
pub(super) type ChainMembers<'a, 'b> = SmallVec<ChainMember<'a, 'b>, 4>;
type Groups<'a, 'b> = SmallVec<MemberChainGroup<'a, 'b>, 4>;

#[derive(Default)]
pub(super) struct MemberChainGroupsBuilder<'a, 'b> {
    /// keeps track of the groups created
    groups: Groups<'a, 'b>,
    /// keeps track of the current group that is being created/updated
    current_group: Option<MemberChainGroup<'a, 'b>>,
}

impl<'a, 'b> MemberChainGroupsBuilder<'a, 'b> {
    /// starts a new group
    pub fn start_group(&mut self, member: ChainMember<'a, 'b>) {
        debug_assert!(self.current_group.is_none());
        let mut group = MemberChainGroup::default();
        group.members.push(member);
        self.current_group = Some(group);
    }

    /// continues of starts a new group
    pub fn start_or_continue_group(&mut self, member: ChainMember<'a, 'b>) {
        match &mut self.current_group {
            None => self.start_group(member),
            Some(group) => group.members.push(member),
        }
    }

    /// clears the current group, and adds it to the groups collection
    pub fn close_group(&mut self) {
        if let Some(group) = self.current_group.take() {
            self.groups.push(group);
        }
    }

    pub(super) fn finish(self) -> TailChainGroups<'a, 'b> {
        let mut groups = self.groups;

        if let Some(group) = self.current_group {
            groups.push(group);
        }

        TailChainGroups { groups }
    }
}

/// Groups following on the head group.
///
/// May be empty if all members are part of the head group
#[derive(Debug)]
pub(super) struct TailChainGroups<'a, 'b> {
    groups: Groups<'a, 'b>,
}

impl<'a, 'b> TailChainGroups<'a, 'b> {
    /// Returns `true` if there are no tail groups.
    pub(crate) fn is_empty(&self) -> bool {
        self.groups.is_empty()
    }

    /// Returns the number of tail groups.
    pub(crate) fn len(&self) -> usize {
        self.groups.len()
    }

    /// Returns the first group
    pub(crate) fn first(&self) -> Option<&MemberChainGroup<'a, 'b>> {
        self.groups.first()
    }

    /// Returns the last group
    pub(crate) fn last(&self) -> Option<&MemberChainGroup<'a, 'b>> {
        self.groups.last()
    }

    /// Removes the first group and returns it
    pub(super) fn pop_first(&mut self) -> Option<MemberChainGroup<'a, 'b>> {
        if self.groups.is_empty() { None } else { Some(self.groups.remove(0)) }
    }

    /// Here we check if the length of the groups exceeds the cutoff or there are comments
    /// This function is the inverse of the prettier function
    /// [Prettier applies]: <https://github.com/prettier/prettier/blob/a043ac0d733c4d53f980aa73807a63fc914f23bd/src/language-js/print/member-chain.js#L342>
    pub(crate) fn is_member_call_chain(&self) -> bool {
        self.groups.len() > 1
    }

    /// Returns an iterator over the groups.
    pub(super) fn iter(&self) -> impl Iterator<Item = &MemberChainGroup<'a, 'b>> {
        self.groups.iter()
    }

    /// Test if any group except the last group [break](FormatElements::will_break).
    pub(super) fn any_except_last_will_break(&self, f: &JsFormatter<'_, 'a>) -> bool {
        let count = self.groups.len().saturating_sub(1);
        for group in self.groups.iter().take(count) {
            if group.will_break(f) {
                return true;
            }
        }

        false
    }

    /// Returns an iterator over all members
    pub(super) fn members(&self) -> impl Iterator<Item = &ChainMember<'a, 'b>> {
        self.groups.iter().flat_map(|group| group.members().iter())
    }
}

impl<'a> Format<'a, JsFormatContext<'a>> for TailChainGroups<'a, '_> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        f.join().entries(self.groups.iter());
    }
}

#[derive(Default)]
pub(super) struct MemberChainGroup<'a, 'b> {
    members: ChainMembers<'a, 'b>,

    /// Stores the formatted result of this group.
    ///
    /// Manual implementation of `Memoized` to only memorizing the formatted result
    /// if [MemberChainGroup::will_break] is called but not otherwise.
    formatted: RefCell<Option<FormatElement<'a>>>,

    needs_empty_line: Cell<bool>,
}

impl<'a, 'b> MemberChainGroup<'a, 'b> {
    pub(super) fn into_members(self) -> ChainMembers<'a, 'b> {
        self.members
    }

    /// Returns the chain members of the group.
    pub(super) fn members(&self) -> &[ChainMember<'a, 'b>] {
        &self.members
    }

    /// Extends the members of this group with the passed in members
    pub(super) fn extend_members(
        &mut self,
        members: impl IntoIterator<Item = ChainMember<'a, 'b>>,
    ) {
        self.members.extend(members);
    }

    /// `tail`: printed inside the indent of the chain's tail.
    pub(super) fn inspect(&self, tail: bool, f: &mut JsFormatter<'_, 'a>) {
        let mut cell = self.formatted.borrow_mut();
        if cell.is_none() {
            let interned = f.intern(&FormatMemberChainGroup { group: self, is_indented: tail });

            if tail {
                self.set_needs_empty_line(self.needs_empty_line_before(f));
            }

            *cell = interned;
        }
    }

    /// The formatted result of this group, once [`Self::inspect`] was called.
    pub(super) fn formatted(&self) -> Option<FormatElement<'a>> {
        self.formatted.borrow().clone()
    }

    /// Formats this group again, see [`JsFormatterExt::format_collapsed`].
    pub(super) fn format_collapsed(
        &self,
        tail: bool,
        comments: CommentSnapshot,
        f: &mut JsFormatter<'_, 'a>,
    ) -> Option<FormatElement<'a>> {
        f.format_collapsed(comments, &FormatMemberChainGroup { group: self, is_indented: tail })
    }

    /// Tests if the formatted result of this group results in a [break](FormatElements::will_break).
    pub(super) fn will_break(&self, _f: &JsFormatter<'_, 'a>) -> bool {
        let cell = self.formatted.borrow_mut();
        if let Some(formatted) = cell.as_ref() {
            formatted.will_break()
        } else {
            unreachable!("Ensure that `inspect` is called before this method")
        }
    }

    pub(crate) fn set_needs_empty_line(&self, v: bool) {
        self.needs_empty_line.set(v);
    }

    pub(crate) fn needs_empty_line(&self) -> bool {
        self.needs_empty_line.get()
    }

    fn needs_empty_line_before(&self, f: &JsFormatter) -> bool {
        let Some((object, property_span, _)) =
            self.members.first().and_then(ChainMember::as_non_computed_member)
        else {
            return false;
        };

        // Prettier doesn't preserve blank lines after a terminal call like `fn()`
        // whose callee is not part of the chain: `fn()\n\n.bar()` becomes `fn().bar()`.
        // <https://github.com/prettier/prettier/blob/812a4d0071270f61a7aa549d625b618be7e09d71/src/language-js/print/member-chain.js#L101-L121>
        if let Expression::CallExpression(call) = object.inner()
            && !call.callee.is_member_expression()
            && !call.callee.is_call_expression()
        {
            return false;
        }

        let source = f.source_text();

        // `A \n\n/* comment . */ . / comment . */ B`
        //    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
        // Check whether has more than 1 continuous new lines before the operator (`.`)
        let start = object.span().end;
        let mut end = property_span.start;

        // We should found the real `end` position that is before comments and it is not after the operator `.`
        if let Some(printed_comment) = f
            .comments()
            .printed_comments()
            .iter()
            .rev()
            .take_while(|c| start <= c.span.start && c.span.end < end)
            .last()
        {
            end = printed_comment.span.start;
        } else if let Some(first_comment) =
            f.comments().comments_before_character(start, b'.').first()
        {
            end = first_comment.span.start;
        }

        // Count the number of continuous new lines
        for (idx, &b) in source.bytes_range(start, end).iter().enumerate() {
            #[expect(clippy::cast_possible_truncation)]
            if matches!(b, b'\n' | b'\r') && source.lines_after(start + idx as u32) > 1 {
                return true;
            }
        }

        false
    }
}

impl<'a, 'b> From<ChainMembers<'a, 'b>> for MemberChainGroup<'a, 'b> {
    fn from(entries: ChainMembers<'a, 'b>) -> Self {
        Self { members: entries, formatted: RefCell::new(None), needs_empty_line: Cell::new(false) }
    }
}

impl std::fmt::Debug for MemberChainGroup<'_, '_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("MemberChainGroup").field(&self.members).finish()
    }
}

impl<'a> Format<'a, JsFormatContext<'a>> for MemberChainGroup<'a, '_> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        if let Some(formatted) = self.formatted.borrow().as_ref() {
            return f.write_element(formatted.clone());
        }

        FormatMemberChainGroup { group: self, is_indented: true }.fmt(f);
    }
}

pub struct FormatMemberChainGroup<'a, 'b, 'g> {
    group: &'g MemberChainGroup<'a, 'b>,
    is_indented: bool,
}

impl<'a> Format<'a, JsFormatContext<'a>> for FormatMemberChainGroup<'a, '_, '_> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        let members = &self.group.members;
        // What follows a comment ending its line is indented, as outside a chain.
        // Only asked with a comment in it
        if !self.is_indented
            && let [first, .., last] = members.as_slice()
            && f.comments().has_comment_in_range(first.span().start, last.span().end)
            && let Some(index) =
                members.iter().skip(1).position(|member| member.starts_line_behind_comment(f))
        {
            let (head, rest) = members.split_at(index + 1);
            f.join().entries(head);
            write!(
                f,
                indent(&format_with(|f| {
                    f.join().entries(rest);
                }))
            );
        } else {
            f.join().entries(members.iter());
        }
        // The ones on the line of the group before the `[` the next one starts with
        if let Some(last) = members.last()
            && let AstNodes::ComputedMemberExpression(next) = last.parent()
            && f.comments().has_comment_before(next.span.end)
        {
            let comments = f.context().comments().comments_before_character(last.span().end, b'[');
            let len = comments.iter().take_while(|comment| !comment.preceded_by_newline()).count();
            write!(f, FormatTrailingComments::Comments(&comments[..len]));
        }
    }
}
