use oxc::{
    ast::{Comment, CommentContent, CommentPlacement, ast::Program},
    syntax::node::NodeId,
};
use oxc_estree::{
    CompactFormatter, Config, ESTree, ESTreeSerializer, Serializer, StructSerializer,
};
use oxc_napi::Comment as JsComment;

/// One link per comment followed by one head per parser node. Links are one-based
/// so the zeroed table represents empty lists. Both transfers consume this layout.
pub fn index_len(program: &Program<'_>) -> usize {
    if program.comments.is_empty() {
        0
    } else {
        program.comments.len() + program.next_node_id.get() as usize
    }
}

pub fn build_index(comments: &[Comment], index: &mut [u32]) {
    let (links, heads) = index.split_at_mut(comments.len());
    for (i, comment) in comments.iter().enumerate().rev() {
        let id = if comment.content == CommentContent::CoverageIgnoreFile {
            NodeId::ROOT
        } else {
            comment.node_id.get().unwrap_or(NodeId::ROOT)
        };
        let head = &mut heads[id.raw().get() as usize];
        #[expect(
            clippy::cast_possible_truncation,
            reason = "Each comment occupies at least two source bytes"
        )]
        let link = i as u32 + 1;
        links[i] = std::mem::replace(head, link);
    }
}

pub fn serialize(program: &Program<'_>, comments: &[JsComment], ts: bool, ranges: bool) -> String {
    let mut index = vec![0; index_len(program)];
    build_index(&program.comments, &mut index);
    // The JS flat list can start with a synthetic hashbang.
    let comments = &comments[comments.len() - program.comments.len()..];
    let config = CommentConfig {
        ts,
        ranges,
        index,
        comments,
        owners: &program.comments,
        remaining: comments.len(),
        ..CommentConfig::default()
    };
    ESTreeSerializer::<_, CompactFormatter>::with_config(program.source_text.len() * 16, config)
        .serialize_with_fixes(program)
}

#[derive(Default)]
struct CommentConfig<'a> {
    ts: bool,
    ranges: bool,
    index: Vec<u32>,
    comments: &'a [JsComment],
    owners: &'a [Comment],
    remaining: usize,
    pending: Group<'a>,
    elisions: Vec<(usize, u32)>,
}

impl CommentConfig<'_> {
    fn push(&mut self, i: usize, dangling: bool) {
        let owner = &self.owners[i];
        let slot = if owner.content == CommentContent::CoverageIgnoreFile {
            CommentPlacement::Leading
        } else if dangling || owner.node_id.get().is_none() {
            CommentPlacement::Dangling
        } else {
            owner.placement
        };
        self.pending.0[slot as usize].push(Attached { comment: &self.comments[i], owner });
        self.remaining -= 1;
    }
}

impl<'a> Config for CommentConfig<'a> {
    const COMMENTS: bool = true;

    fn new(ts: bool, ranges: bool) -> Self {
        Self { ts, ranges, ..Self::default() }
    }

    fn include_ts_fields(&self) -> bool {
        self.ts
    }

    fn ranges(&self) -> bool {
        self.ranges
    }

    fn fixes(&self) -> bool {
        true
    }

    fn append_comments(&mut self, id: u32, dangling: bool) {
        // ID zero is shared by synthetic identifiers and the program. The
        // program is serialized last and collects any omitted owners below.
        if id == 0 || self.remaining == 0 {
            return;
        }
        let mut link = std::mem::take(&mut self.index[self.comments.len() + id as usize]);
        while link != 0 {
            let i = link as usize - 1;
            link = std::mem::replace(&mut self.index[i], u32::MAX);
            self.push(i, dangling);
        }
    }

    fn record_elision(&mut self, id: u32, array_depth: usize) {
        if self.remaining != 0 && self.index[self.comments.len() + id as usize] != 0 {
            self.elisions.push((array_depth, id));
        }
    }

    fn take_comments(&mut self, id: u32, depth: usize) -> impl ESTree + use<'a> {
        while let Some((_, hole)) = self.elisions.pop_if(|(parent, _)| *parent == depth) {
            self.append_comments(hole, true);
        }
        if id == oxc_estree::PROGRAM_COMMENT_ID {
            if self.remaining == 0 {
                return None;
            }
            for i in 0..self.comments.len() {
                if self.index[i] != u32::MAX {
                    self.push(i, self.owners[i].node_id.get() != Some(NodeId::ROOT));
                }
            }
        } else {
            self.append_comments(id, false);
        }
        if self.pending.0.iter().all(Vec::is_empty) {
            return None;
        }
        let mut group = std::mem::take(&mut self.pending);
        for slot in &mut group.0 {
            slot.sort_unstable_by_key(|c| c.comment.start);
        }
        Some(group)
    }
}

#[derive(Default)]
struct Group<'a>([Vec<Attached<'a>>; 3]);

impl ESTree for Group<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        let mut state = serializer.serialize_struct();
        for (name, slot) in ["leading", "trailing", "dangling"].into_iter().zip(&self.0) {
            state.serialize_field(name, &slot.as_slice());
        }
        state.end();
    }
}

struct Attached<'a> {
    comment: &'a JsComment,
    owner: &'a Comment,
}

impl ESTree for Attached<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        let Self { comment, owner } = self;
        let mut state = serializer.serialize_struct();
        state.serialize_field("type", comment.r#type.as_str());
        state.serialize_field("value", comment.value.as_str());
        state.serialize_field("start", &comment.start);
        state.serialize_field("end", &comment.end);
        if state.ranges() {
            state.serialize_field("range", &[comment.start, comment.end]);
        }
        state.serialize_field("precededByNewline", &owner.preceded_by_newline());
        state.serialize_field("followedByNewline", &owner.followed_by_newline());
        state.serialize_field("isLegal", &owner.is_legal());
        state.end();
    }
}
