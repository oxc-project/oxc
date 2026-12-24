//! Values Prettier lays out by rules of their own: `srcset`'s candidates and `allow`'s permissions policy directives.

use oxc_allocator::{Allocator, StringBuilder};
use oxc_formatter_core::{
    builders::{
        if_group_breaks, if_group_fits_on_line, soft_block_indent, soft_line_break_or_space, space,
        text,
    },
    write,
};

use super::{
    HtmlishFormatter, format_with,
    quote::{escape_quote, laid_out_quote, quote_str, write_quoted_in},
};
use crate::tree::collapse_whitespace;

pub(super) struct Candidate<'a> {
    url: &'a str,
    /// The descriptor's number as printed, and its unit (`w` / `h` / `x`).
    descriptor: Option<(&'a str, &'a str)>,
}

/// One candidate per line when long, descriptors aligned on their decimal point.
pub(super) fn write_srcset<'a>(
    candidates: &[Candidate<'a>],
    quote: u8,
    f: &mut HtmlishFormatter<'_, 'a>,
) {
    let max_url = candidates.iter().map(|c| c.url.len()).max().unwrap_or(0);
    let left = |number: &str| number.find('.').unwrap_or(number.len());
    let max_left = candidates.iter().filter_map(|c| c.descriptor.map(|d| left(d.0))).max();
    let max_left = max_left.unwrap_or(0);
    let mut padding = StringBuilder::new_in(f.allocator());
    padding.push_ascii_byte_repeat(b' ', max_url + 1 + max_left);
    let padding = padding.into_str();
    write_quoted_in(
        quote_str(quote),
        &soft_block_indent(&format_with(|f| {
            for (i, c) in candidates.iter().enumerate() {
                if i > 0 {
                    write!(f, [",", soft_line_break_or_space()]);
                }
                let url = escape_quote(c.url, quote, f);
                write!(f, text(url));
                if let Some((number, unit)) = c.descriptor {
                    let padding = &padding[..max_url - c.url.len() + 1 + max_left - left(number)];
                    write!(
                        f,
                        [
                            if_group_breaks(&text(padding)),
                            if_group_fits_on_line(&space()),
                            text(number),
                            text(unit)
                        ]
                    );
                }
            }
        })),
        f,
    );
}

/// `@prettier/parse-srcset`: `None` for what it rejects (a bad descriptor, or no candidate),
/// and for mixed descriptor kinds, which Prettier does not print either.
pub(super) fn parse_srcset<'a>(
    input: &'a str,
    allocator: &'a Allocator,
) -> Option<Vec<Candidate<'a>>> {
    let is_ws = |c: char| c.is_ascii_whitespace();
    let mut candidates = vec![];
    let mut kind = None;
    let mut rest = input;
    loop {
        rest = rest.trim_start_matches(|c| is_ws(c) || c == ',');
        if rest.is_empty() {
            break;
        }
        let url_end = rest.find(is_ws).unwrap_or(rest.len());
        let mut url = &rest[..url_end];
        rest = &rest[url_end..];
        let descriptors = if url.ends_with(',') {
            url = url.trim_end_matches(',');
            ""
        } else {
            // Descriptors up to the next `,` outside parentheses
            rest = rest.trim_ascii_start();
            let mut depth = 0;
            let mut end = rest.len();
            for (i, c) in rest.char_indices() {
                match c {
                    '(' => depth += 1,
                    ')' if depth > 0 => depth -= 1,
                    ',' if depth == 0 => {
                        end = i;
                        break;
                    }
                    _ => {}
                }
            }
            let descriptors = &rest[..end];
            rest = rest.get(end + 1..).unwrap_or("");
            descriptors
        };
        let mut descriptor = None;
        for d in descriptors.split_ascii_whitespace() {
            let unit = d.chars().last()?;
            let (value, unit_str) = d.split_at(d.len() - unit.len_utf8());
            let parsed = match unit {
                'w' | 'h' if value.bytes().all(|b| b.is_ascii_digit()) => {
                    value.parse::<f64>().ok().filter(|&v| v > 0.0)
                }
                // A zero density is kept (DIVERGENCES.md#srcset-zero-density)
                'x' if is_floating_point(value) => value.parse::<f64>().ok().filter(|&v| v >= 0.0),
                _ => None,
            }?;
            // One descriptor per candidate and one kind per list:
            // a second is an error to Prettier or a mix it rejects.
            if descriptor.is_some() || kind.is_some_and(|kind| kind != unit) {
                return None;
            }
            kind = Some(unit);
            descriptor =
                Some((allocator.alloc_str(zmij_ecma::Buffer::new().format(parsed)), unit_str));
        }
        candidates.push(Candidate { url, descriptor });
    }
    (!candidates.is_empty()).then_some(candidates)
}

/// `/^-?(?:[0-9]+|[0-9]*\.[0-9]+)(?:[eE][+-]?[0-9]+)?$/`
fn is_floating_point(value: &str) -> bool {
    let value = value.strip_prefix('-').unwrap_or(value);
    let (mantissa, exponent) = match value.find(['e', 'E']) {
        Some(i) => (&value[..i], Some(&value[i + 1..])),
        None => (value, None),
    };
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let mantissa_ok = match mantissa.split_once('.') {
        Some((int, frac)) => (int.is_empty() || digits(int)) && digits(frac),
        None => digits(mantissa),
    };
    let exponent_ok = exponent.is_none_or(|e| digits(e.strip_prefix(['+', '-']).unwrap_or(e)));
    mantissa_ok && exponent_ok
}

/// `allow` (permissions policy): one directive per line when long, `;` between them.
pub(super) fn write_permissions_policy<'a>(value: &'a str, f: &mut HtmlishFormatter<'_, 'a>) {
    let quote = laid_out_quote(value, f);
    let directives: Vec<&'a str> = value
        .split(';')
        .map(|token| collapse_whitespace(f.allocator(), token))
        .filter(|directive| !directive.is_empty())
        .map(|directive| escape_quote(directive, quote, f))
        .collect();
    let quote = quote_str(quote);
    if directives.is_empty() {
        write!(f, [text(quote), text(quote)]);
        return;
    }
    write_quoted_in(
        quote,
        &soft_block_indent(&format_with(|f| {
            for (i, directive) in directives.iter().enumerate() {
                write!(f, text(directive));
                if i + 1 == directives.len() {
                    write!(f, if_group_breaks(&text(";")));
                } else {
                    write!(f, [";", soft_line_break_or_space()]);
                }
            }
        })),
        f,
    );
}
