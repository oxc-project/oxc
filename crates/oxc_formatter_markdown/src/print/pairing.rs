//! Delimiter pairing check: the parser's resolver run on the text about to be printed.
//!
//! Marker normalization (`_` to `*`, `__` to `**`) and line joining change the neighbors of every
//! `*` / `_` / `~` run, and with them which runs pair (flanking, the rule of three, family order).
//! Instead of predicting that, the printed text is tokenized into runs and handed to
//! `oxc_markdown_parser::attention::pairs`; the result must be the tree being printed.
//! When it is not, the paragraph is printed again with its markers as written.

use std::iter;

use oxc_markdown_parser::{
    Constructs,
    attention::{Pair, Run, pairs},
    escapes_next,
};

/// A printed-offset annotation recorded while collecting phrasing content.
#[derive(Clone, Copy, Debug)]
pub enum Mark {
    /// An emphasis / strong / strikethrough node: the offsets of its opening and closing marker.
    Delimiter { open: u32, close: u32, strong: bool },
    /// Text whose delimiter characters never pair (code span, HTML, autolink, math, ...).
    Opaque { start: u32, end: u32 },
    /// A link's text: its runs resolve on their own (bracket level).
    Group { start: u32, end: u32 },
}

/// A delimiter run of the printed text, and where it is.
struct PrintedRun {
    at: u32,
    run: Run,
}

/// Whether the runs of `flat` (the printed text) form exactly the nodes in `marks`.
pub fn consistent(constructs: &Constructs, flat: &str, marks: &[Mark]) -> bool {
    let to_u32 = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
    // Group 0 is the whole text, the others the link texts: links never nest, so these are disjoint and in print order
    let links: Vec<(u32, u32)> = marks
        .iter()
        .filter_map(|m| match m {
            Mark::Group { start, end } => Some((*start, *end)),
            _ => None,
        })
        .collect();
    debug_assert!(links.is_sorted_by(|a, b| a.1 <= b.0));
    let group_of = |offset: u32| -> usize {
        let i = links.partition_point(|&(_, end)| end <= offset);
        links.get(i).filter(|&&(start, _)| start <= offset).map_or(0, |_| i + 1)
    };

    // Every run outside opaque text (recorded in print order, so a cursor suffices), escapes skipped
    let mut opaque = marks.iter().filter_map(|m| match m {
        Mark::Opaque { start, end } => Some((*start, *end)),
        _ => None,
    });
    let mut next_opaque = opaque.next();
    let bytes = flat.as_bytes();
    // The runs of each group, and the nodes they must form
    let mut groups: Vec<(Vec<PrintedRun>, Vec<Pair>)> =
        iter::repeat_with(Default::default).take(links.len() + 1).collect();
    let mut i = 0;
    while i < bytes.len() {
        let at = to_u32(i);
        if let Some((start, end)) = next_opaque
            && at >= start
        {
            i = i.max(end as usize);
            next_opaque = opaque.next();
            continue;
        }
        match bytes[i] {
            b'\\' if escapes_next(bytes, i) => i += 2,
            marker @ (b'*' | b'_' | b'~') => {
                let len = bytes[i..].iter().take_while(|&&b| b == marker).count();
                let prev = flat[..i].chars().next_back();
                let next = flat[i + len..].chars().next();
                let run = Run::new(marker, len, prev, next, constructs);
                groups[group_of(at)].0.push(PrintedRun { at, run });
                i += len;
            }
            _ => i += 1,
        }
    }

    for mark in marks {
        let Mark::Delimiter { open, close, strong } = *mark else { continue };
        let (runs, expected) = &mut groups[group_of(open)];
        let index_of = |offset: u32| -> Option<usize> {
            let i = runs.partition_point(|r| r.at + to_u32(r.run.len) <= offset);
            runs.get(i).is_some_and(|r| r.at <= offset).then_some(i)
        };
        if let (Some(opener), Some(closer)) = (index_of(open), index_of(close)) {
            expected.push(Pair { opener, closer, strong });
        }
    }

    groups.into_iter().enumerate().all(|(group, (runs, mut expected))| {
        expected.sort_unstable();
        let runs: Vec<Run> = runs.iter().map(|r| r.run).collect();
        pairs(&runs, group != 0) == expected
    })
}
