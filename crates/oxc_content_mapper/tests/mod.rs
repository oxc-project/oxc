use oxc_allocator::Allocator;
use oxc_content_mapper::{
    Fidelity, MappedFile, MappedOutput, MappedTextBuilder, MappingError, PositionEncoding,
    SpanKind, SpanMapping, TransformResult,
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_parser::Source;
use oxc_span::Span;

/// A language whose files are a title line and a TypeScript expression.
const ORIGINAL: &str = "título 😀\ncount + ;";

fn span_of(text: &str, needle: &str) -> Span {
    let start = u32::try_from(text.find(needle).unwrap()).unwrap();
    Span::sized(start, u32::try_from(needle.len()).unwrap())
}

fn map_title_language(original: &str) -> MappedOutput {
    let (title, expression) = original.split_once('\n').unwrap();
    let mut builder = MappedTextBuilder::new(original);
    builder
        .synthesize("export const title = ")
        .atom("\"title\"", span_of(original, title))
        .synthesize(";\n(")
        .verbatim(span_of(original, expression));
    builder.finish(".ts")
}

fn result(output: MappedOutput) -> TransformResult {
    TransformResult { output, diagnostics: vec![], supplemental: vec![] }
}

fn mapped(original: &str) -> MappedFile {
    MappedFile::new(result(map_title_language(original)), original, PositionEncoding::Utf8).unwrap()
}

#[test]
fn parser_diagnostic_points_at_original_text() {
    let source = mapped(ORIGINAL).source;
    let allocator = Allocator::default();
    let parsed = Source::from_str(&source.text, source.source_type().unwrap(), &allocator).parse();
    let diagnostics = source.map_diagnostics(parsed.diagnostics).into_vec();
    assert_eq!(diagnostics[0].labels[0].span(), span_of(ORIGINAL, ";"));
}

#[test]
fn fidelity() {
    let source = mapped(ORIGINAL).source;
    let to_original = |needle| source.span_map.to_original(span_of(&source.text, needle));
    let title = span_of(ORIGINAL, "título 😀");

    assert_eq!(to_original("count"), (span_of(ORIGINAL, "count"), Fidelity::Exact));
    assert_eq!(to_original("itle\""), (title, Fidelity::Atom));
    assert_eq!(
        to_original("title\";\n(count"),
        (Span::new(0, span_of(ORIGINAL, "count").end), Fidelity::Approximate)
    );
    assert_eq!(to_original("export"), (Span::empty(0), Fidelity::None));
    assert_eq!(to_original(";\n("), (Span::empty(title.end), Fidelity::None));
}

#[test]
fn synthesized_diagnostic_has_no_label() {
    let source = mapped(ORIGINAL).source;
    let synthesized = span_of(&source.text, "export");
    let user_text = span_of(&source.text, "count");

    let diagnostic = source.map_diagnostic(OxcDiagnostic::error("x").with_label(synthesized));
    assert!(diagnostic.labels.is_empty());
    assert!(diagnostic.note.is_some());

    let diagnostic =
        source.map_diagnostic(OxcDiagnostic::error("x").with_labels([synthesized, user_text]));
    assert_eq!(diagnostic.labels.len(), 1);
    assert_eq!(diagnostic.labels[0].span(), span_of(ORIGINAL, "count"));
    assert!(diagnostic.note.is_none());
}

#[test]
fn contract_violations() {
    let violation = |edit: fn(&mut Vec<SpanMapping>)| {
        let mut output = map_title_language(ORIGINAL);
        edit(&mut output.mappings);
        MappedFile::new(result(output), ORIGINAL, PositionEncoding::Utf8).unwrap_err()
    };
    assert!(matches!(violation(|m| m.reverse()), MappingError::Overlap { .. }));
    assert!(matches!(violation(|m| m[1].virtual_span.end += 1), MappingError::Overlap { .. }));
    assert!(matches!(violation(|m| m[1].original_span.end += 1), MappingError::OutOfBounds { .. }));
    assert!(matches!(
        violation(|m| m[0].kind = SpanKind::Verbatim),
        MappingError::VerbatimMismatch { .. }
    ));
    assert_eq!(
        violation(|m| m[0].original_span.end = 2),
        MappingError::InvalidOffset { offset: 2 }
    );
}

#[cfg(feature = "serialize")]
mod serialize {
    use oxc_content_mapper::{DirectivePolicy, SpanFeatures};
    use serde_json::json;

    use super::*;

    fn parse(value: serde_json::Value) -> TransformResult {
        serde_json::from_value(value).unwrap()
    }

    #[test]
    fn utf16_offsets() {
        // `é` and `😀` are 1 and 2 UTF-16 units, but 2 and 4 bytes.
        let original = "é😀x";
        let result = parse(json!({
            "text": "é😀;x",
            "extension": ".ts",
            "mappings": [[0, 3, 0, 3, 0], [4, 1, 3, 1, 0, 1, "from a later version"]],
            "diagnosticDirectives": {
                "unusedExpectDirectiveDiagnostics": [{ "code": 2578, "messageText": "Unused" }],
                "directives": [[0, 0, 0, 3, 0], [1, 2, 3, 4, 1, 0]],
            },
            "diagnostics": [{ "messageText": "bad", "start": 1, "length": 2, "code": 1 }],
            "supplemental": [{ "text": "", "extension": ".ts", "mappings": null }],
        }));
        let file = MappedFile::new(result, original, PositionEncoding::Utf16).unwrap();

        let mappings = file.source.span_map.mappings();
        assert_eq!(mappings[0].virtual_span, Span::new(0, 6));
        assert_eq!(mappings[0].features, SpanFeatures::all());
        assert_eq!(mappings[1].virtual_span, Span::new(7, 8));
        assert_eq!(mappings[1].original_span, Span::new(6, 7));
        assert_eq!(mappings[1].features, SpanFeatures::HOVER);

        let directive = file.source.directives.directives[1];
        assert_eq!(directive.policy, DirectivePolicy::Expect);
        assert_eq!(directive.original_span, Span::new(2, 6));
        assert_eq!(directive.virtual_span, Span::new(6, 7));

        assert_eq!(file.diagnostics.into_vec()[0].labels[0].span(), Span::new(2, 6));
        assert_eq!(file.supplemental.len(), 1);
    }

    #[test]
    fn offset_inside_surrogate_pair() {
        let result = parse(json!({
            "text": "x", "extension": ".ts", "mappings": [[0, 1, 0, 2, 1]],
        }));
        assert_eq!(
            MappedFile::new(result, "é😀", PositionEncoding::Utf16).unwrap_err(),
            MappingError::InvalidOffset { offset: 2 }
        );
    }

    #[test]
    fn round_trip() {
        let result = result(map_title_language(ORIGINAL));
        assert_eq!(parse(serde_json::to_value(&result).unwrap()), result);
    }
}
