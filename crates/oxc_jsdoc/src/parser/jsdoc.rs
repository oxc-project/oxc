use std::cell::OnceCell;

use oxc_span::Span;

use super::{jsdoc_parts::JSDocCommentPart, jsdoc_tag::JSDocTag, parse::parse_jsdoc};

type ParsedJSDoc<'a> = (JSDocCommentPart<'a>, Vec<JSDocTag<'a>>);

#[derive(Debug, Clone)]
pub struct JSDoc<'a> {
    raw: &'a str,
    /// Cached+parsed JSDoc comment and tags
    cached: OnceCell<ParsedJSDoc<'a>>,
    pub span: Span,
}

impl<'a> JSDoc<'a> {
    /// comment_content: Inside of /**HERE*/, not include `/**` and `*/`
    /// span: `Span` for this JSDoc comment, range for `/**HERE*/`
    pub fn new(comment_content: &'a str, span: Span) -> JSDoc<'a> {
        Self { raw: comment_content, cached: OnceCell::new(), span }
    }

    pub fn comment(&self) -> JSDocCommentPart<'a> {
        self.parse().0
    }

    /// Returns the full `/** ... */` comment span, including the opening `/**`
    /// and closing `*/` delimiters excluded from [`JSDoc::span`].
    pub fn comment_span(&self) -> Span {
        Span::new(self.span.start.saturating_sub(3), self.span.end.saturating_add(2))
    }

    pub fn tags(&self) -> &Vec<JSDocTag<'a>> {
        &self.parse().1
    }

    fn parse(&self) -> &ParsedJSDoc<'a> {
        self.cached.get_or_init(|| parse_jsdoc(self.raw, self.span.start))
    }
}

#[cfg(test)]
mod test {
    use oxc_span::Span;

    #[test]
    fn parses_with_double_backticks() {
        let source = "\
 * Handle whitespace rendering based on meta string
 *
 * `` ```js :whitespace[=all|boundary|trailing] ``
 *
 * @param parser - Code parser instance
 * @param meta - Meta string
 * @param globalOption - Global whitespace option
 *
 * @example
 * ```ts
 * metaWhitespace(parser, ':whitespace=all', true)
 * ```
 ";
        #[expect(clippy::cast_possible_truncation)]
        let jsdoc = super::JSDoc::new(source, Span::new(0, source.len() as u32));
        let tags = jsdoc.tags();
        assert_eq!(tags.len(), 4);
        assert_eq!(tags[0].kind.parsed(), "param");
        assert_eq!(tags[1].kind.parsed(), "param");
        assert_eq!(tags[2].kind.parsed(), "param");
        assert_eq!(tags[3].kind.parsed(), "example");
    }

    #[test]
    fn parses_tags_after_math_interval_notation() {
        let source = "\
 * Random float in [min, max).
 * @param {number} min - Minimum float value.
 * @param {number} max - Maximum float value.
 * @returns {number} Random float in [min, max).
 ";
        #[expect(clippy::cast_possible_truncation)]
        let jsdoc = super::JSDoc::new(source, Span::new(0, source.len() as u32));
        let tags = jsdoc.tags();
        assert_eq!(tags.len(), 3);
        assert_eq!(tags[0].kind.parsed(), "param");
        assert_eq!(tags[1].kind.parsed(), "param");
        assert_eq!(tags[2].kind.parsed(), "returns");
    }

    #[test]
    fn parses_string_literal_type_containing_brace() {
        // https://github.com/oxc-project/oxc/issues/32556
        let source = "\
 * @param {\"}\"} name - The closing brace.
 * @param {Record<\"}\", number>} counts - Counts by closing brace.
 ";
        #[expect(clippy::cast_possible_truncation)]
        let jsdoc = super::JSDoc::new(source, Span::new(0, source.len() as u32));
        let tags = jsdoc.tags();
        assert_eq!(tags.len(), 2);

        let (type_part, name_part, comment_part) = tags[0].type_name_comment();
        assert_eq!(type_part.unwrap().raw(), "{\"}\"}");
        assert_eq!(name_part.unwrap().raw(), "name");
        assert_eq!(comment_part.parsed(), "- The closing brace.");

        let (type_part, name_part, comment_part) = tags[1].type_name_comment();
        assert_eq!(type_part.unwrap().raw(), "{Record<\"}\", number>}");
        assert_eq!(name_part.unwrap().raw(), "counts");
        assert_eq!(comment_part.parsed(), "- Counts by closing brace.");
    }

    #[test]
    fn comment_span_includes_delimiters() {
        let source = "/**\n * @throws\n */";
        let content = &source[3..source.len() - 2];
        #[expect(clippy::cast_possible_truncation)]
        let jsdoc = super::JSDoc::new(content, Span::new(3, (source.len() - 2) as u32));
        assert_eq!(jsdoc.comment_span().source_text(source), source);

        let synthetic = super::JSDoc::new("", Span::new(0, 0));
        assert_eq!(synthetic.comment_span(), Span::new(0, 2));
    }
}
