//! Semantic fingerprint: what formatting must leave unchanged.
//!
//! Idempotency (`format(format(x)) == format(x)`) only says the output is stable;
//! a corrupted output is often a fixpoint (a list that became a paragraph, an escape that became an entity).
//! This walks the AST of the input and of the output and serializes the MEANING only,
//! so `fingerprint(x) == fingerprint(format(x))` is `parse(format(x)) ≅ parse(x)`.
//!
//! Ignored, because formatting may change them:
//! spans; the style facts this AST records and mdast does not (markers, fence chars, ATX vs setext,
//! break kinds, indented vs fenced); text splitting and runs of spaces, tabs and newlines; which item makes a list loose
//! (Prettier's `massage-ast` drops `spread` / `isAligned` too, and collapses whitespace in labels and inline code).
//!
//! Compared, where Prettier's `massage-ast` looks away:
//! - whether a list is tight. Rarely changed on purpose: a list after a heading in an item loses its blank line, as in Prettier
//! - text content (decoded, whitespace collapsed, told apart from syntax): Prettier drops `text` nodes, which is where its escaping bugs hide
//! - code block content: Prettier drops `code.value` because it formats the embedded language;
//!   ours stays verbatim until embedding lands (then the content of dispatched languages gets exempted)
//!
//! Front matter is compared verbatim: nothing formats it without a dispatcher.
//!
//! Every entry is one line; nesting is indentation, so a mismatch reads as a diff.

use std::fmt::Write as _;

use cow_utils::CowUtils;

use oxc_formatter_markdown::ParsedMarkdown;
use oxc_markdown_parser::{
    Segment, Span,
    ast::{
        Block, CodeBlockKind, Inline, LinkKind, ListItem, ListMarker, MdxExpression,
        MdxJsxAttribute, MdxJsxAttributeValue, MdxJsxTag, ReferenceKind, TableAlign,
    },
    decode, label, lexical,
};

pub fn fingerprint(parsed: &ParsedMarkdown<'_>) -> String {
    let mut w = Walker { source: parsed.source, out: String::new(), depth: 0 };
    if let Some(front_matter) = &parsed.front_matter {
        w.line(&format!("front-matter {:?}", front_matter.raw));
    }
    w.blocks(&parsed.root.children);
    w.out
}

struct Walker<'s> {
    source: &'s str,
    out: String,
    depth: usize,
}

impl Walker<'_> {
    fn line(&mut self, s: &str) {
        for _ in 0..self.depth {
            self.out.push_str("  ");
        }
        self.out.push_str(s);
        self.out.push('\n');
    }

    fn nested(&mut self, f: impl FnOnce(&mut Self)) {
        self.depth += 1;
        f(self);
        self.depth -= 1;
    }

    fn raw(&self, span: Span) -> &str {
        span.slice(self.source)
    }

    /// Verbatim lines; trailing spaces / tabs are a formatter freedom (dropped before every line break).
    fn joined(&self, pieces: &[Segment]) -> String {
        Segment::join(self.source, pieces)
            .split('\n')
            .map(|line| line.trim_end_matches([' ', '\t']))
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn blocks(&mut self, blocks: &[Block<'_>]) {
        for block in blocks {
            self.block(block);
        }
    }

    fn block(&mut self, block: &Block<'_>) {
        match block {
            Block::Paragraph(p) => {
                let text = self.inlines(&p.children);
                self.line(&format!("paragraph {text}"));
            }
            Block::Heading(h) => {
                let text = self.inlines(&h.children);
                self.line(&format!("heading {} {text}", h.level));
            }
            Block::ThematicBreak(_) => self.line("thematic-break"),
            Block::CodeBlock(c) => {
                // Fenced vs indented is a style fact; the info string and the content are not.
                let info = match c.kind {
                    // The info string is printed as `lang meta` with one space between;
                    // escapes and entities are decoded like text.
                    CodeBlockKind::Fenced { lang, meta, .. } => [lang, meta]
                        .into_iter()
                        .flatten()
                        .map(|part| decode::decode(self.raw(part), true))
                        .collect::<Vec<_>>()
                        .join(" "),
                    CodeBlockKind::Indented => String::new(),
                };
                let content = self.joined(&c.lines);
                self.line(&format!("code [{info}] {content:?}"));
            }
            Block::HtmlBlock(h) => {
                // Trailing blank lines of an unclosed block (type 1-5 at EOF) render as nothing
                let content = self.joined(&h.lines);
                let content = content.trim_end_matches('\n');
                self.line(&format!("html {content:?}"));
            }
            Block::Blockquote(q) => {
                self.line("blockquote");
                self.nested(|w| w.blocks(&q.children));
            }
            Block::List(l) => {
                let head = match l.marker {
                    ListMarker::Bullet { .. } => "list bullet".to_string(),
                    ListMarker::Ordered { .. } => {
                        // Only the start number is semantic; the rest are renumbered freely
                        let start = l
                            .children
                            .first()
                            .and_then(|item| lexical::ordered_number(self.raw(item.marker)))
                            .unwrap_or(1);
                        format!("list ordered start={start}")
                    }
                };
                self.line(&format!("{head} tight={}", l.tight));
                self.nested(|w| {
                    for item in &l.children {
                        w.list_item(item);
                    }
                });
            }
            Block::Definition(d) => {
                let label = label::normalize(&self.joined(&d.label)).into_owned();
                let dest = decode::destination(self.source, &d.destination);
                let title = d.title.as_ref().map(|t| decode::title(self.source, t));
                self.line(&format!("definition [{label}] {dest} {title:?}"));
            }
            Block::Table(t) => {
                let align: Vec<&str> = t
                    .align
                    .iter()
                    .map(|a| match a {
                        TableAlign::None => "-",
                        TableAlign::Left => "l",
                        TableAlign::Center => "c",
                        TableAlign::Right => "r",
                    })
                    .collect();
                self.line(&format!("table {}", align.join("")));
                self.nested(|w| {
                    for row in &t.children {
                        let cells: Vec<String> =
                            row.children.iter().map(|cell| w.inlines(&cell.children)).collect();
                        w.line(&format!("row {cells:?}"));
                    }
                });
            }
            Block::FootnoteDefinition(fd) => {
                let label = label::normalize(self.raw(fd.label)).into_owned();
                self.line(&format!("footnote-definition [{label}]"));
                self.nested(|w| w.blocks(&fd.children));
            }
            Block::MathBlock(m) => {
                let meta = m.meta.map(|s| self.raw(s).to_string());
                let content = self.joined(&m.lines);
                self.line(&format!("math {meta:?} {content:?}"));
            }
            Block::Liquid(l) => {
                let content = self.joined(&l.pieces);
                self.line(&format!("liquid {content:?}"));
            }
            Block::ContainerDirective(d) => {
                let opening = self.raw(d.opening).trim();
                let closed = d.closing.is_some();
                self.line(&format!("directive {opening:?} closed={closed}"));
                self.nested(|w| w.blocks(&d.children));
            }
            Block::MdxEsm(n) => {
                let raw = self.raw(n.span);
                self.line(&format!("mdx-esm {raw:?}"));
            }
            Block::MdxExpression(n) => self.line(&format!("mdx-expression {}", self.code(n))),
            Block::MdxJsx(j) => {
                self.line(&format!("mdx-jsx <{}>", self.tag(&j.opening)));
                self.nested(|w| w.blocks(&j.children));
            }
        }
    }

    fn list_item(&mut self, item: &ListItem<'_>) {
        let head = match item.checkbox {
            Some(c) if c.checked => "item [x]",
            Some(_) => "item [ ]",
            None => "item",
        };
        self.line(head);
        self.nested(|w| w.blocks(&item.children));
    }

    /// Phrasing content as one string: texts concatenate, so how they were split does not matter.
    fn inlines(&self, inlines: &[Inline<'_>]) -> String {
        let mut out = String::new();
        for inline in inlines {
            self.inline(inline, &mut out);
        }
        collapse_whitespace(&out)
    }

    fn inline(&self, inline: &Inline<'_>, out: &mut String) {
        match inline {
            // Escaped, so that text never reads as syntax: `\{a}` is not `<expression {a}>`
            Inline::Text(t) => {
                out.push_str(&decode::decode(self.raw(t.span), true).cow_replace('<', "<lt>"));
            }
            Inline::SoftBreak(_) => out.push(' '),
            Inline::HardBreak(_) => out.push_str("<br>"),
            Inline::Emphasis(e) => {
                out.push_str("<em>");
                for child in &e.children {
                    self.inline(child, out);
                }
                out.push_str("</em>");
            }
            Inline::Strong(s) => {
                out.push_str("<strong>");
                for child in &s.children {
                    self.inline(child, out);
                }
                out.push_str("</strong>");
            }
            Inline::Strikethrough(s) => {
                out.push_str("<del>");
                for child in &s.children {
                    self.inline(child, out);
                }
                out.push_str("</del>");
            }
            Inline::CodeSpan(c) => {
                // Prettier's massage: `\n` inside inline code is a space (whitespace is content here)
                let content =
                    Segment::join(self.source, &c.pieces).cow_replace('\n', " ").into_owned();
                opaque("code", &content, out);
            }
            Inline::Link(l) => {
                out.push_str("<a ");
                self.link_kind(&l.kind, out);
                out.push('>');
                for child in &l.children {
                    self.inline(child, out);
                }
                out.push_str("</a>");
            }
            Inline::Image(i) => {
                out.push_str("<img ");
                self.link_kind(&i.kind, out);
                out.push_str(" alt=");
                for child in &i.children {
                    self.inline(child, out);
                }
                out.push('>');
            }
            Inline::Autolink(a) => {
                let _ = write!(out, "<autolink {}>", self.raw(a.span));
            }
            // As text: it has no syntax of its own, and GitHub ends some elsewhere than our parser (`_a@b.c_`)
            Inline::AutolinkLiteral(a) => out.push_str(self.raw(a.span)),
            Inline::HtmlInline(h) => opaque("html", &self.joined(&h.pieces), out),
            Inline::FootnoteReference(r) => {
                let _ = write!(out, "<sup [{}]>", label::normalize(self.raw(r.label)));
            }
            Inline::MathSpan(m) => opaque("math", &self.joined(&m.pieces), out),
            // Its runs of line breaks and tabs become one space, but for `proseWrap: preserve`
            Inline::WikiLink(w) => opaque("wiki", &collapse_whitespace(self.raw(w.span)), out),
            Inline::Liquid(l) => opaque("liquid", &self.joined(&l.pieces), out),
            Inline::MdxExpression(n) => opaque("expression", &self.code(n), out),
            Inline::MdxDirectiveAttributes(n) => {
                opaque("attributes", &Segment::join(self.source, &n.pieces), out);
            }
            Inline::MdxJsx(j) => {
                let _ = write!(out, "<mdx {}>", self.tag(&j.opening));
                for child in &j.children {
                    self.inline(child, out);
                }
                out.push_str("</mdx>");
            }
        }
    }

    /// The code of an MDX expression: its lines can be indented at will,
    /// but for those that start inside a string or a template literal, which are values, the end of the line before them too.
    fn code(&self, expression: &MdxExpression<'_>) -> String {
        let literals = expression.literal_lines(self.source);
        let lines = expression.code_pieces(self.source).enumerate().map(|(i, piece)| {
            let line = self.raw(piece.span);
            let line = if literals[i].is_some() { line } else { line.trim_start() };
            if literals.get(i + 1).is_some_and(Option::is_some) { line } else { line.trim_end() }
        });
        visible(&format!("{{{}}}", lines.collect::<Vec<_>>().join("\n")))
    }

    /// An MDX tag's name and attributes, strings decoded.
    fn tag(&self, tag: &MdxJsxTag<'_>) -> String {
        let name = |parts: &[Span]| parts.iter().map(|part| self.raw(*part)).collect::<String>();
        let mut out = name(&tag.name);
        for attribute in &tag.attributes {
            out.push(' ');
            let attribute = match attribute {
                MdxJsxAttribute::Spread(n) => {
                    out.push_str(&self.code(n));
                    continue;
                }
                MdxJsxAttribute::Named(attribute) => attribute,
            };
            out.push_str(&name(&attribute.name));
            match &attribute.value {
                None => {}
                Some(MdxJsxAttributeValue::Expression(n)) => {
                    let _ = write!(out, "={}", self.code(n));
                }
                Some(MdxJsxAttributeValue::String(n)) => {
                    let value: Vec<_> = n.value_pieces(self.source).collect();
                    let value = Segment::join(self.source, &value);
                    let _ = write!(
                        out,
                        "={}",
                        visible(&format!("{:?}", decode::decode(&value, false)))
                    );
                }
            }
        }
        out
    }

    fn link_kind(&self, kind: &LinkKind<'_>, out: &mut String) {
        match kind {
            LinkKind::Inline { destination, title } => {
                // `<dest>` vs bare is a style fact; the destination text is not.
                let dest = decode::destination(self.source, destination);
                let _ = write!(out, "href={dest}");
                if let Some(title) = title {
                    let _ = write!(out, " title={:?}", decode::title(self.source, title));
                }
            }
            LinkKind::Reference { kind, label: pieces } => {
                let kind = match kind {
                    ReferenceKind::Full => "full",
                    ReferenceKind::Collapsed => "collapsed",
                    ReferenceKind::Shortcut => "shortcut",
                };
                let label = label::normalize(&self.joined(pieces)).into_owned();
                let _ = write!(out, "ref={kind} [{label}]");
            }
        }
    }
}

/// Syntax with no phrasing content of its own; whitespace in it is content.
fn opaque(name: &str, content: &str, out: &mut String) {
    let _ = write!(out, "<{name} {}>", visible(content));
}

/// Whitespace that is no formatter freedom, kept from `collapse_whitespace`.
fn visible(s: &str) -> String {
    s.cow_replace(' ', "\u{2420}")
        .cow_replace('\n', "\u{2424}")
        .cow_replace('\t', "\u{2409}")
        .into_owned()
}

/// Runs of the formatter's word separators are its freedom (`proseWrap`, indentation);
/// any other whitespace (U+00A0, U+3000) is content.
fn collapse_whitespace(s: &str) -> String {
    s.split([' ', '\t', '\n']).filter(|word| !word.is_empty()).collect::<Vec<_>>().join(" ")
}
