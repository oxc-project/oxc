use oxc_syntax::line_terminator::is_line_terminator;

/// Quote state while scanning a tag type or name, mirroring `parse_jsdoc`.
///
/// Delimiters inside `'...'`, `"..."`, and `` `...` `` literals are literal
/// text, so they must not affect range tracking. Quotes are line-scoped:
/// the state is reset at every line terminator.
#[derive(Default)]
struct QuoteState {
    in_double_quotes: bool,
    in_single_quotes: bool,
    in_backticks: bool,
}

impl QuoteState {
    fn toggle(&mut self, ch: char) {
        match ch {
            '"' if !self.in_single_quotes && !self.in_backticks => {
                self.in_double_quotes = !self.in_double_quotes;
            }
            '\'' if !self.in_double_quotes && !self.in_backticks => {
                self.in_single_quotes = !self.in_single_quotes;
            }
            '`' if !self.in_double_quotes && !self.in_single_quotes => {
                self.in_backticks = !self.in_backticks;
            }
            _ => {}
        }
    }

    fn reset(&mut self) {
        *self = Self::default();
    }

    fn is_active(&self) -> bool {
        self.in_double_quotes || self.in_single_quotes || self.in_backticks
    }
}

// Find the type annotation range `{...}` at the start of the string (after whitespace).
// According to JSDoc spec, type annotations must appear at the beginning of the tag body.
// Curly braces appearing later (e.g. `{@link Foo}` in descriptions) are not type annotations.
pub fn find_type_range(s: &str) -> Option<(usize, usize)> {
    let trimmed = s.trim_start();
    if !trimmed.starts_with('{') {
        return None;
    }

    let offset = s.len() - trimmed.len();
    let mut brace_count = 0;
    let mut quotes = QuoteState::default();

    for (idx, ch) in trimmed.char_indices() {
        match ch {
            '"' | '\'' | '`' => quotes.toggle(ch),
            ch if is_line_terminator(ch) => quotes.reset(),
            '{' if !quotes.is_active() => {
                brace_count += 1;
            }
            '}' if !quotes.is_active() => {
                brace_count -= 1;
                if brace_count == 0 {
                    return Some((offset, offset + idx + 1));
                }
            }
            _ => {}
        }
    }
    None
}

// Like a token but whitespace may appear inside of optional type syntax
// e.g. `[foo = 1]`, `[bar="here inside of string"]`, `[ baz = [ "a b", "c" ] ]`
pub fn find_type_name_range(s: &str) -> Option<(usize, usize)> {
    // Not optional type syntax
    if !s.trim_start().starts_with('[') {
        return find_token_range(s);
    }

    let mut bracket = 0;
    let mut start = None;
    let mut quotes = QuoteState::default();
    for (idx, ch) in s.char_indices() {
        if ch.is_whitespace() {
            if is_line_terminator(ch) {
                quotes.reset();
            }

            if bracket != 0 {
                continue;
            }

            if let Some(start) = start {
                return Some((start, idx));
            }
        } else {
            match ch {
                '"' | '\'' | '`' => quotes.toggle(ch),
                '[' if !quotes.is_active() => bracket += 1,
                ']' if !quotes.is_active() => bracket -= 1,
                _ => {}
            }

            if start.is_none() {
                start = Some(idx);
            }
        }
    }

    // Everything is a token
    if let Some(start) = start
        && bracket == 0
    {
        return Some((start, s.len()));
    }

    None
}

// Find inline token string as range
pub fn find_token_range(s: &str) -> Option<(usize, usize)> {
    let mut start = None;
    for (idx, ch) in s.char_indices() {
        // `{` may appear just after `@kind{type}`
        // Other syntax characters also can be splitter...?
        if ch.is_whitespace() || ch == '{' {
            if let Some(start) = start {
                return Some((start, idx));
            }
        } else if start.is_none() {
            start = Some(idx);
        }
    }

    // Everything is a token
    if let Some(start) = start {
        return Some((start, s.len()));
    }

    None
}

/// Returns the byte length of the leading whitespace and JSDoc comment line
/// leaders (`*` markers) at the start of `s`.
///
/// A `*` is only treated as a line leader when it is preceded by a line
/// terminator, matching how `eslint-plugin-jsdoc` strips line-leading `*`
/// delimiters before parsing a tag name:
///
/// ```text
/// /**
///  * @param {string}
///  *   foo - The foo.
///  *   ^^^ the name is `foo`, not `*`
///  *\/
/// ```
///
/// A `*` on the tag's first line is not a leader (it is part of the tag body).
pub fn skip_leading_line_leaders(s: &str) -> usize {
    let mut offset = 0;
    let mut rest = s;

    loop {
        let trimmed = rest.trim_start_matches(char::is_whitespace);
        let ws_len = rest.len() - trimmed.len();
        if ws_len == 0 {
            break;
        }
        let has_line_terminator = rest[..ws_len].chars().any(is_line_terminator);
        offset += ws_len;
        rest = trimmed;

        if has_line_terminator && rest.starts_with('*') {
            let stripped = rest.trim_start_matches('*');
            offset += rest.len() - stripped.len();
            rest = stripped;
        } else {
            break;
        }
    }

    offset
}

#[cfg(test)]
mod test {
    use super::{
        find_token_range, find_type_name_range, find_type_range, skip_leading_line_leaders,
    };

    #[test]
    fn skip_leading_line_leaders_len() {
        for (actual, expect) in [
            ("", 0),
            ("n1 c1", 0),
            (" n2", 1),
            ("\nfoo", 1),
            ("\n *   foo - The foo.", 6),
            ("\r\n * \t foo bar", 7),
            ("\n *\n * foo", 7),
            ("\n ** foo", 5),
            ("\n * *foo", 4),
            ("\n * * bar", 4),
            (" * foo", 1),
            ("*foo", 0),
            ("\n", 1),
        ] {
            assert_eq!(skip_leading_line_leaders(actual), expect, "{actual:?}");
        }
    }

    #[test]
    fn extract_type_part_range() {
        for (actual, expect) in [
            ("{t1}", Some("{t1}")),
            (" { t2 } ", Some("{ t2 }")),
            ("x{{ t3: string }}x", None),
            ("{t4} name", Some("{t4}")),
            (" {t5} ", Some("{t5}")),
            ("{t6 x", None),
            ("t7", None),
            ("{{t8}", None),
            ("", None),
            ("entries Description {@link Type}", None),
            ("name See {@link Foo} and {@link Bar}", None),
            ("bar - With braces {}", None),
            ("{[ true, false ]}", Some("{[ true, false ]}")),
            (
                "{{
t9a: string;
t9b: number;
}}",
                Some("{{\nt9a: string;\nt9b: number;\n}}"),
            ),
            // Braces inside quoted literals do not end the type (#32556)
            (r#"{"}"} name - desc"#, Some(r#"{"}"}"#)),
            (r#"{"["} name"#, Some(r#"{"["}"#)),
            (r"{'{'} name", Some(r"{'{'}")),
            (r"{`}`} name", Some(r"{`}`}")),
            (r#"{Record<"}", number>} counts"#, Some(r#"{Record<"}", number>}"#)),
            (r#"{`${"{"}`} name"#, Some(r#"{`${"{"}`}"#)),
            // An unterminated quote swallows the rest, like `parse_jsdoc`
            (r#"{"} name"#, None),
        ] {
            assert_eq!(find_type_range(actual).map(|(s, e)| &actual[s..e]), expect);
        }
    }

    #[test]
    fn extract_type_name_part_range() {
        for (actual, expect) in [
            ("", None),
            ("n1", Some("n1")),
            (" n2 ", Some("n2")),
            (" n3 n3", Some("n3")),
            ("[n4]\n", Some("[n4]")),
            ("[n5 = 1]", Some("[n5 = 1]")),
            ("  [n6 = [1,[2, [3]]]]  ", Some("[n6 = [1,[2, [3]]]]")),
            (r#"[n7 = "foo bar"]"#, Some(r#"[n7 = "foo bar"]"#)),
            ("n.n8", Some("n.n8")),
            ("n[].n9", Some("n[].n9")),
            (r#"[ n10 = ["{}", "[]"] ]"#, Some(r#"[ n10 = ["{}", "[]"] ]"#)),
            ("[n11... c11]", Some("[n11... c11]")),
            ("[n12[]\nc12]", Some("[n12[]\nc12]")),
            ("n12.n12", Some("n12.n12")),
            ("n13[].n13", Some("n13[].n13")),
            // if square brackets are unmatched, `None`
            ("[n12[]\nc12", None),
            ("[n12\nc12", None),
            // Brackets inside quoted default values do not end the name (#32556)
            (r#"[foo="]"] desc"#, Some(r#"[foo="]"]"#)),
            (r#"[ n = "}" ] desc"#, Some(r#"[ n = "}" ]"#)),
            (r"[name='`']", Some(r"[name='`']")),
            (r#"[name="`"]"#, Some(r#"[name="`"]"#)),
        ] {
            assert_eq!(find_type_name_range(actual).map(|(s, e)| &actual[s..e]), expect);
        }
    }

    #[test]
    fn extract_token_part_range() {
        for (actual, expect) in [
            ("k1", Some("k1")),
            ("k2 x", Some("k2")),
            (" k3 ", Some("k3")),
            ("k4\ny", Some("k4")),
            ("", None),
            (" トークン5\n", Some("トークン5")),
            ("\nk6\nx", Some("k6")),
            ("k7{", Some("k7")),
        ] {
            assert_eq!(find_token_range(actual).map(|(s, e)| &actual[s..e]), expect);
        }
    }
}
