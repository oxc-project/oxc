use cow_utils::CowUtils;
use oxc_htmlish_parser::{
    Allocator, Dialect, Parser,
    ast::{Element, Namespace, NodeKind},
};
use oxc_span::SourceType;

use crate::{frameworks::FrameworkOptions, loader::JavaScriptSource};

pub(super) fn parse(source_text: &str) -> Vec<JavaScriptSource> {
    let allocator = Allocator::default();
    let parse =
        |source| Parser::new(&allocator, source, Dialect::Html).with_html_raw_text().parse();
    // A malformed or unfinished tag should not hide earlier complete scripts.
    let Ok(root) = parse(source_text).or_else(|err| parse(&source_text[..err.span.start as usize]))
    else {
        return vec![];
    };

    root.nodes
        .iter()
        .filter_map(|node| {
            let NodeKind::Element(element) = &node.kind else { return None };
            if element.namespace != Namespace::Html || element.key != "script" {
                return None;
            }

            let start = element.start_tag.end;
            let end = element.end_tag?.span.start;
            if start == end {
                return None;
            }
            Some(JavaScriptSource::partial_with_framework_options(
                script_type(element, source_text)?,
                FrameworkOptions::Html,
                start,
                end,
            ))
        })
        .collect()
}

// https://html.spec.whatwg.org/multipage/scripting.html#prepare-the-script-element
fn script_type(element: &Element<'_>, source: &str) -> Option<SourceType> {
    let mut script_type = None;
    let mut language = None;
    for attr in &element.attributes {
        let name = attr.name.slice(source);
        let value = attr.value.map_or("", |value| value.span.slice(source));
        if name.eq_ignore_ascii_case("src") {
            return None;
        }
        if name.eq_ignore_ascii_case("type") {
            script_type.get_or_insert(value);
        } else if name.eq_ignore_ascii_case("language") {
            language.get_or_insert(value);
        }
    }

    let legacy;
    let value = match (script_type, language) {
        (Some(""), _) | (None, None | Some("")) => return Some(SourceType::script()),
        (Some(value), _) => value.trim_ascii(),
        (None, Some(lang)) => {
            legacy = format!("text/{lang}");
            &legacy
        }
    };

    // https://mimesniff.spec.whatwg.org/#javascript-mime-type-essence-match
    match value.cow_to_ascii_lowercase().as_ref() {
        "module" => Some(SourceType::mjs()),
        "application/ecmascript"
        | "application/javascript"
        | "application/x-ecmascript"
        | "application/x-javascript"
        | "text/ecmascript"
        | "text/javascript"
        | "text/javascript1.0"
        | "text/javascript1.1"
        | "text/javascript1.2"
        | "text/javascript1.3"
        | "text/javascript1.4"
        | "text/javascript1.5"
        | "text/jscript"
        | "text/livescript"
        | "text/x-ecmascript"
        | "text/x-javascript" => Some(SourceType::script()),
        _ => None,
    }
}

#[cfg(test)]
mod test {
    use crate::loader::partial_loader::{PartialLoader, test_utils::SourcePart};

    fn scripts<'a>(ext: &str, text: &'a str) -> Vec<SourcePart<'a>> {
        SourcePart::collect(PartialLoader::from_ext(ext).unwrap().parse(text), text)
    }

    #[test]
    fn inline_scripts() {
        let html = r#"<title>π</title>
            <!-- <script>ignored()</script> -->
            <div title="<script>ignored()</script>"></div>
            <textarea><script>ignored()</script></textarea>
            <SCRIPT data-test=">" TYPE=text/JAVASCRIPT>first()</SCRIPT>
            <script type=" Module ">export default 1</script>
            <script>last()</script>"#;
        for ext in ["html", "htm"] {
            let parts = scripts(ext, html);
            assert_eq!(parts.len(), 3);
            assert_eq!(parts[0].start as usize, html.find("first()").unwrap());
            assert_eq!(parts[0].source_text, "first()");
            assert!(parts[0].source_type.is_script());
            assert_eq!(parts[1].source_text, "export default 1");
            assert!(parts[1].source_type.is_module());
            assert_eq!(parts[2].source_text, "last()");
            assert!(parts[2].source_type.is_script());
        }
    }

    #[test]
    fn malformed_markup() {
        let parts = scripts("html", "<script>first()</script><script>unfinished(");
        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0].source_text, "first()");
    }

    #[test]
    fn raw_text() {
        let parts = scripts(
            "html",
            "
            <iframe><script>ignored()</script></iframe>
            <noscript><script>ignored()</script></noscript>
            <xmp><script>text</xmp><script>ok()</script>
            <plaintext></plaintext><script>ignored()</script>",
        );
        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0].source_text, "ok()");
    }

    #[test]
    fn script_types() {
        let html = r#"<script type="module" SRC="external.js">ignored()</script>
            <script type="application/ld+json">{}</script>
            <script type="importmap">{}</script>
            <script type="speculationrules">{}</script>
            <script language="vbscript">ignored()</script>
            <script type="text/javascript;charset=utf-8">ignored()</script>
            <script type="">one()</script>
            <script language="JavaScript1.2">two()</script>
            <script type="application/x-javascript">three()</script>"#;
        let parts = scripts("html", html);
        assert_eq!(
            parts.iter().map(|part| part.source_text).collect::<Vec<_>>(),
            ["one()", "two()", "three()"]
        );
    }
}
