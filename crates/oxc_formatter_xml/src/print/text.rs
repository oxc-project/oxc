//! Character data: as written (split at line breaks), or re-flowed as words.

use oxc_formatter_core::{
    builders::{group, literal_line_break, soft_line_break_or_space, text},
    write,
};

use super::{XmlFormatter, format_with};

/// `text` as written: each `\n` is a literal line break, which starts the next line at column 0.
pub fn write_as_written<'a>(raw: &'a str, f: &mut XmlFormatter<'_, 'a>) {
    for (index, line) in raw.split('\n').enumerate() {
        if index > 0 {
            write!(f, literal_line_break());
        }
        if !line.is_empty() {
            write!(f, text(line));
        }
    }
}

/// `text` (a TEXT token) trimmed, each of its lines filled with its words.
pub fn write_filled<'a>(raw: &'a str, f: &mut XmlFormatter<'_, 'a>) {
    let content = raw.trim_matches(is_js_whitespace);
    write!(
        f,
        group(&format_with(|f| {
            for (index, line) in content.split('\n').enumerate() {
                if index > 0 {
                    write!(f, literal_line_break());
                }
                if line.is_empty() {
                    continue;
                }
                let mut fill = f.fill();
                for word in words(line) {
                    fill.entry(&soft_line_break_or_space(), &text(word));
                }
                fill.finish();
            }
        }))
    );
}

/// Whether `raw` is only JavaScript whitespace (a TEXT token the plugin trims to nothing).
pub fn is_blank(raw: &str) -> bool {
    raw.trim_matches(is_js_whitespace).is_empty()
}

/// JavaScript's `\s`.
fn is_js_whitespace(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202f}'
                | '\u{205f}'
                | '\u{3000}'
                | '\u{feff}'
    )
}

/// `line.split(/\b( +)\b/g)` without the separators: a run of spaces splits only between two word characters
/// (JavaScript's `\w`: ASCII letters, digits and `_`).
fn words(line: &str) -> Vec<&str> {
    let bytes = line.as_bytes();
    let is_word = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let mut words = Vec::new();
    let mut start = 0;
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] != b' ' {
            at += 1;
            continue;
        }
        let run_end = at + bytes[at..].iter().take_while(|&&b| b == b' ').count();
        if at > 0 && is_word(bytes[at - 1]) && bytes.get(run_end).is_some_and(|&b| is_word(b)) {
            words.push(&line[start..at]);
            start = run_end;
        }
        at = run_end;
    }
    words.push(&line[start..]);
    words
}
