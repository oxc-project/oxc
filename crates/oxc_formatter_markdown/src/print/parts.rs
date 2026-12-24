//! The fill of one phrasing content: every line break kept and every whitespace that may break is a separator,
//! everything else (words, markers, code spans) is content.

use oxc_allocator::{Allocator, ArenaVec, StringBuilder};
use oxc_formatter_core::{
    Format,
    builders::{
        dedent_to_root, hard_line_break, literal_line_break, mark_as_root,
        soft_line_break_or_space, text,
    },
    write,
};

use crate::{context::MarkdownFormatContext, print::Mark};

use super::{MarkdownFormatter, format_with};

/// A piece of fill content.
#[derive(Clone, Copy)]
enum Atom<'a> {
    Str(&'a str),
    /// A line break inside a verbatim inline construct (HTML, liquid, code span):
    /// the next line resumes at the container's content column, the only indention the parser strips.
    VerbatimLine,
    /// The same inside JavaScript that moves with its first line: the next line resumes at the current indention.
    MovedLine,
}

impl<'a> Format<'a, MarkdownFormatContext<'a>> for Atom<'a> {
    fn fmt(&self, f: &mut MarkdownFormatter<'_, 'a>) {
        match self {
            Atom::Str(s) => write!(f, text(s)),
            // Containers mark their content column as root; a list item's extra alignment
            // (checkbox, tab width) is not stripped by the parser and must not be printed here
            Atom::VerbatimLine => write!(f, dedent_to_root(&hard_line_break())),
            Atom::MovedLine => write!(f, hard_line_break()),
        }
    }
}

/// A fill separator: the line after a break is measured from its own start.
/// Ordered by strength, adjacent ones collapse to the strongest.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sep {
    Line,
    /// A kept soft break, or a backslash hard break.
    HardLine,
    /// A two-space hard break: keeps its trailing whitespace and resumes at the current indention.
    LiteralLine,
}

impl<'a> Format<'a, MarkdownFormatContext<'a>> for Sep {
    fn fmt(&self, f: &mut MarkdownFormatter<'_, 'a>) {
        match self {
            Sep::Line => write!(f, soft_line_break_or_space()),
            Sep::HardLine => write!(f, hard_line_break()),
            Sep::LiteralLine => write!(f, mark_as_root(&literal_line_break())),
        }
    }
}

#[derive(Clone, Copy)]
enum Item<'a> {
    Atom(Atom<'a>),
    Sep(Sep),
}

/// The alternating content / separator list of one fill, flat (no per-word allocation);
/// runs of atoms are grouped when the fill is written.
pub struct Parts<'a> {
    items: ArenaVec<'a, Item<'a>>,
    /// The source the texts are sliced from: adjacent slices of it join into one atom.
    source: &'a str,
    /// Bytes of `flat` pushed so far: the printed offset of what comes next.
    len: u32,
    /// The delimiter nodes, opaque text and link texts pushed, by printed offset (`pairing`).
    pub marks: Vec<Mark>,
    /// Whether there is more than whitespace since the last kept break, wherever the lines wrap.
    /// MDX tags and expressions do not count (`mdx/inline.rs` puts it back after one).
    pub line_has_word: bool,
}

impl<'a> Item<'a> {
    /// The item as the parser will read it: a break is a newline, a line a space.
    fn flat(&self) -> &'a str {
        match self {
            Item::Atom(Atom::Str(s)) => s,
            Item::Atom(_) | Item::Sep(Sep::HardLine | Sep::LiteralLine) => "\n",
            Item::Sep(Sep::Line) => " ",
        }
    }
}

impl<'a> Parts<'a> {
    pub fn new(allocator: &'a Allocator, source: &'a str) -> Self {
        Self {
            items: ArenaVec::new_in(&allocator),
            source,
            len: 0,
            marks: Vec::new(),
            line_has_word: false,
        }
    }

    pub fn len(&self) -> u32 {
        self.len
    }

    pub fn push_str(&mut self, s: &'a str) {
        // A raw newline in content resumes at column 0 (`push_lines` places continuation lines)
        debug_assert!(!s.contains('\n'), "multi-line content must go through `push_lines`: {s:?}");
        if !s.is_empty() {
            self.push_atom(Atom::Str(s));
        }
    }

    fn push_atom(&mut self, atom: Atom<'a>) {
        self.push(Item::Atom(atom));
    }

    /// Adjacent separators collapse to the strongest (a text edge next to a soft break).
    pub fn push_sep(&mut self, sep: Sep) {
        self.line_has_word &= sep == Sep::Line;
        if let Some(Item::Sep(existing)) = self.items.last_mut() {
            *existing = (*existing).max(sep);
        } else {
            self.push(Item::Sep(sep));
        }
    }

    fn push(&mut self, item: Item<'a>) {
        self.len += u32::try_from(item.flat().len()).unwrap_or(u32::MAX);
        if !self.line_has_word
            && let Item::Atom(Atom::Str(s)) = item
        {
            self.line_has_word = s.bytes().any(|b| !matches!(b, b' ' | b'\t'));
        }
        // Words and the spaces between them as written print as one text
        if let Item::Atom(Atom::Str(s)) = item
            && let Some(Item::Atom(Atom::Str(last))) = self.items.last_mut()
            && let Some(joined) = join_in_source(self.source, last, s)
        {
            *last = joined;
            return;
        }
        self.items.push(item);
    }

    /// Every item is text (no separator), and they join into `raw` (however split).
    #[cfg(debug_assertions)]
    pub fn is_text(&self, raw: &str, allocator: &'a Allocator) -> bool {
        self.items.iter().all(|item| matches!(item, Item::Atom(Atom::Str(_))))
            && self.flat(allocator) == raw
    }

    pub fn mark(&mut self, mark: Mark) {
        self.marks.push(mark);
    }

    /// The content as the parser will read it.
    pub fn flat(&self, allocator: &'a Allocator) -> &'a str {
        let mut out = StringBuilder::with_capacity_in(self.len as usize, allocator);
        for item in &self.items {
            out.push_str(item.flat());
        }
        out.into_str()
    }

    /// Whether the content reads as `raw` does (`flat`, without building it):
    /// the same bytes, a separator standing for one space or newline (either is whitespace to a delimiter run).
    pub fn reads_as(&self, raw: &str) -> bool {
        let mut rest = raw.as_bytes();
        for item in &self.items {
            rest = match item {
                Item::Sep(_) => match rest {
                    [b' ' | b'\n', tail @ ..] => tail,
                    _ => return false,
                },
                Item::Atom(_) => match rest.strip_prefix(item.flat().as_bytes()) {
                    Some(tail) => tail,
                    None => return false,
                },
            };
        }
        rest.is_empty()
    }

    /// Verbatim `value` split into lines, a [`Atom::VerbatimLine`] between them.
    pub fn push_lines(&mut self, value: &'a str) {
        for (i, line) in value.split('\n').enumerate() {
            if i > 0 {
                self.push_atom(Atom::VerbatimLine);
            }
            self.push_str(line);
        }
    }

    /// A line break inside of a node. `moves`: the next line resumes at the current indention, not at the container's.
    pub fn push_line_break(&mut self, moves: bool) {
        self.push_atom(if moves { Atom::MovedLine } else { Atom::VerbatimLine });
    }

    /// The content on one line (table cells): every separator is a space.
    pub fn into_str(self, allocator: &'a Allocator) -> &'a str {
        if let [Item::Atom(Atom::Str(s))] = self.items.as_slice() {
            return s;
        }
        let mut out = StringBuilder::new_in(allocator);
        for item in &self.items {
            match item {
                Item::Atom(Atom::Str(s)) => out.push_str(s),
                _ => out.push(' '),
            }
        }
        out.into_str()
    }

    pub fn write_fill(self, f: &mut MarkdownFormatter<'_, 'a>) {
        // One line of text (or none): a fill with no separator and no line break decides nothing
        if self.items.iter().all(|item| matches!(item, Item::Atom(Atom::Str(_)))) {
            write_atoms(&self.items, f);
            return;
        }
        let mut fill = f.fill();
        let mut sep = Sep::Line;
        let mut run_start = 0;
        for (i, item) in self.items.iter().enumerate() {
            if let Item::Sep(next) = item {
                // A fill alternates content / separator;
                // a separator with no content before it gets an empty entry.
                let run = &self.items[run_start..i];
                fill.entry(&sep, &format_with(|f| write_atoms(run, f)));
                sep = *next;
                run_start = i + 1;
            }
        }
        let run = &self.items[run_start..];
        fill.entry(&sep, &format_with(|f| write_atoms(run, f)));
        fill.finish();
    }
}

/// `a` and `b` as one slice of `source`, when `a` is a slice of it, `b` reads as the source continuing,
/// and a space is on the boundary.
///
/// The space keeps the joined text printing, measuring and host-escaping
/// (markdown-in-js's `` \` ``, `${`) exactly as the two did.
fn join_in_source<'a>(source: &'a str, a: &str, b: &str) -> Option<&'a str> {
    if !(a.ends_with(' ') || b.starts_with(' ')) {
        return None;
    }
    // `a` starts within `source`, and `get` checks the joined text ends within it
    let start = a.as_ptr().addr().checked_sub(source.as_ptr().addr())?;
    let joined = source.get(start..start + a.len() + b.len())?;
    // A slice of it right after `a` (the common case) needs no byte compare
    (a.as_bytes().as_ptr_range().end == b.as_ptr() || joined.ends_with(b)).then_some(joined)
}

fn write_atoms<'a>(items: &[Item<'a>], f: &mut MarkdownFormatter<'_, 'a>) {
    for item in items {
        if let Item::Atom(atom) = item {
            atom.fmt(f);
        }
    }
}
