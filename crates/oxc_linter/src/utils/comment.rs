use oxc_ast::Comment;

fn has_only_whitespace_before(source_text: &str, byte_pos: usize) -> bool {
    let line_start = source_text[..byte_pos].rfind('\n').map_or(0, |index| index + 1);
    source_text[line_start..byte_pos].trim().is_empty()
}

fn has_only_whitespace_after(source_text: &str, byte_pos: usize) -> bool {
    let rest = &source_text[byte_pos..];
    let line_end = rest.find('\n').unwrap_or(rest.len());
    rest[..line_end].trim().is_empty()
}

/// Counts the lines occupied by a comment.
///
/// The count only includes lines which contain no code, only the comment.
/// When `skip_blank_lines` is set, lines inside a block comment which are
/// completely blank are not counted, so that callers which already skip blank
/// lines do not exclude them twice.
pub fn count_comment_lines(comment: &Comment, source_text: &str, skip_blank_lines: bool) -> usize {
    if comment.is_line() {
        return usize::from(has_only_whitespace_before(source_text, comment.span.start as usize));
    }

    let start_is_comment_only =
        has_only_whitespace_before(source_text, comment.span.start as usize);
    let end_is_comment_only = has_only_whitespace_after(source_text, comment.span.end as usize);

    let content_span = comment.content_span();
    let content = &source_text[content_span.start as usize..content_span.end as usize];

    let Some(first_newline) = content.find('\n') else {
        return usize::from(start_is_comment_only && end_is_comment_only);
    };

    let mut count = usize::from(start_is_comment_only) + usize::from(end_is_comment_only);
    let last_newline = content.rfind('\n').unwrap_or(first_newline);
    if first_newline < last_newline {
        let interior = &content[first_newline + 1..last_newline];
        count += if skip_blank_lines {
            interior.split('\n').filter(|line| !line.trim().is_empty()).count()
        } else {
            interior.bytes().filter(|&byte| byte == b'\n').count() + 1
        };
    }

    count
}

#[cfg(test)]
mod test {
    use super::*;
    use oxc_allocator::Allocator;
    use oxc_parser::Source;
    use oxc_semantic::SemanticBuilder;
    use oxc_span::SourceType;

    #[test]
    fn test_count_comment_lines() {
        let cases: Vec<(&str, SourceType, Vec<usize>)> = vec![
            // Line comments - standalone
            ("// This is a comment\nlet x = 1;", SourceType::default(), vec![1]),
            ("    // This is a comment\nlet x = 1;", SourceType::default(), vec![1]),
            // Line comments - with code on same line
            ("let x = 1; // comment", SourceType::default(), vec![0]),
            // Multiple line comments
            (
                "// Comment 1\n// Comment 2\n// Comment 3\nlet x = 1;",
                SourceType::default(),
                vec![1, 1, 1],
            ),
            // Block comments - single line standalone
            ("/* comment */\nlet x = 1;", SourceType::default(), vec![1]),
            // Block comments - single line with code
            ("let x = /* comment */ 1;", SourceType::default(), vec![0]),
            // Block comments - empty
            ("/**/\nlet x = 1;", SourceType::default(), vec![1]),
            // Block comments - multiline with delimiters on own lines
            (
                "/*\n * This is a\n * multi-line comment\n */\nlet x = 1;",
                SourceType::default(),
                vec![4],
            ),
            // Block comments - multiline with leading whitespace
            ("    /*\n     * Comment\n     */\nlet x = 1;", SourceType::default(), vec![3]),
            // Block comments - multiline with start delimiter sharing line with code
            ("let y = 2; /*\n * Comment\n */\nlet x = 1;", SourceType::default(), vec![2]),
            // Block comments - multiline with end delimiter sharing line with code
            ("/*\n * Comment\n */ let x = 1;", SourceType::default(), vec![2]),
            // Block comments - multiline with both delimiters sharing lines with code
            ("let y = 2; /*\n * Comment\n */ let x = 1;", SourceType::default(), vec![1]),
            ("/*\n*/\nlet x = 1;", SourceType::default(), vec![2]),
            ("/*\n\n*/\nlet x = 1;", SourceType::default(), vec![3]),
            ("let y = 2; /*\n\n*/ let x = 1;", SourceType::default(), vec![1]),
            ("/*\n a\n\n*/\nlet x = 1;", SourceType::default(), vec![4]),
            ("/*\r\n a\r\n\r\n   \r\n b\r\n*/\r\nlet x = 1;", SourceType::default(), vec![6]),
            // JSX comments
            (
                r"export function Component() {
        // hello
        /*
        cons
        */
  return (
    <div>
      {/* hello */}
      <span>content</span>
    </div>
  );
}",
                SourceType::tsx(),
                vec![1, 3, 0],
            ),
        ];

        for (source, source_type, expected_counts) in cases {
            let allocator = Allocator::default();
            let ret = Source::from_str(source, source_type, &allocator).parse();
            assert!(ret.diagnostics.is_empty());
            let semantic = SemanticBuilder::new_linter().build(&ret.program).semantic;
            let comments = semantic.comments();

            assert_eq!(
                comments.len(),
                expected_counts.len(),
                "Expected {} comments in source: {:?}",
                expected_counts.len(),
                source
            );

            for (i, expected_count) in expected_counts.iter().enumerate() {
                let actual_count = count_comment_lines(&comments[i], source, false);
                assert_eq!(
                    actual_count, *expected_count,
                    "Comment {i} in source {source:?} expected {expected_count} lines but got {actual_count}",
                );
            }
        }
    }

    #[test]
    fn test_count_comment_lines_skip_blank_lines() {
        let cases: Vec<(&str, SourceType, Vec<usize>)> = vec![
            ("// This is a comment\nlet x = 1;", SourceType::default(), vec![1]),
            ("/*\n a\n\n\n b\n*/\nlet x = 1;", SourceType::default(), vec![4]),
            ("let y = 2; /*\n a\n\n b\n*/ let x = 1;", SourceType::default(), vec![2]),
            ("let x = /* comment */ 1;", SourceType::default(), vec![0]),
            ("/*\n a\n b\n*/\nlet x = 1;", SourceType::default(), vec![4]),
            ("/*\n*/\nlet x = 1;", SourceType::default(), vec![2]),
            ("/*\n\n*/\nlet x = 1;", SourceType::default(), vec![2]),
            ("let y = 2; /*\n\n*/ let x = 1;", SourceType::default(), vec![0]),
            ("/*\n a\n\n*/\nlet x = 1;", SourceType::default(), vec![3]),
            ("/*\n   \n\t\n*/\nlet x = 1;", SourceType::default(), vec![2]),
            ("/*\r\n a\r\n\r\n   \r\n b\r\n*/\r\nlet x = 1;", SourceType::default(), vec![4]),
        ];

        for (source, source_type, expected_counts) in cases {
            let allocator = Allocator::default();
            let ret = Source::from_str(source, source_type, &allocator).parse();
            assert!(ret.diagnostics.is_empty());
            let semantic = SemanticBuilder::new_linter().build(&ret.program).semantic;
            let comments = semantic.comments();

            assert_eq!(
                comments.len(),
                expected_counts.len(),
                "Expected {} comments in source: {:?}",
                expected_counts.len(),
                source
            );

            for (i, expected_count) in expected_counts.iter().enumerate() {
                let actual_count = count_comment_lines(&comments[i], source, true);
                assert_eq!(
                    actual_count, *expected_count,
                    "Comment {i} in source {source:?} expected {expected_count} lines but got {actual_count}",
                );
            }
        }
    }
}
