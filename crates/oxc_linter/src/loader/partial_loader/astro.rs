use memchr::memmem::{Finder, FinderRev};

use oxc_span::SourceType;

use crate::loader::JavaScriptSource;

use super::{
    AttributeValue, COMMENT_END, COMMENT_START, SCRIPT_END, SCRIPT_START, find_attribute,
    find_script_closing_angle, find_script_start,
};

const ASTRO_SPLIT: &str = "---";

pub struct AstroPartialLoader<'a> {
    source_text: &'a str,
}

impl<'a> AstroPartialLoader<'a> {
    pub fn new(source_text: &'a str) -> Self {
        Self { source_text }
    }

    /// Find the JS/TS code in the file.
    ///
    /// The sections must be returned in the order they appear in the file, and must not overlap.
    /// See [`PartialLoader::parse`].
    ///
    /// [`PartialLoader::parse`]: super::PartialLoader::parse
    pub fn parse(self) -> Vec<JavaScriptSource> {
        let mut results = vec![];
        let mut start = 0;
        if let Some((frontmatter, frontmatter_end)) = self.parse_frontmatter() {
            start = frontmatter_end;
            results.push(frontmatter);
        }
        results.extend(self.parse_scripts(start));
        results
    }

    /// Parse `---` frontmatter block
    #[expect(clippy::cast_possible_truncation)]
    fn parse_frontmatter(&self) -> Option<(JavaScriptSource, usize)> {
        let split_finder = Finder::new(ASTRO_SPLIT);
        let mut offsets = split_finder
            .find_iter(self.source_text.as_bytes())
            .filter(|offset| self.is_fence(*offset));

        let start = offsets.next()?;
        if !self.source_text[self.text_start()..start].chars().all(char::is_whitespace) {
            return None;
        }
        let end = offsets.next()?;

        let Ok(start) = u32::try_from(start) else {
            return None;
        };
        let Ok(end) = u32::try_from(end) else {
            return None;
        };

        // move start to the end of the ASTRO_SPLIT
        let start = start + ASTRO_SPLIT.len() as u32;
        let frontmatter = JavaScriptSource::partial(SourceType::ts(), start, end);

        Some((frontmatter, end as usize + ASTRO_SPLIT.len()))
    }

    /// Return the byte offset after a leading byte order mark (BOM), or `0` if none is present.
    /// `char::is_whitespace` returns `false` for `U+FEFF`, so fence checks start after the BOM.
    fn text_start(&self) -> usize {
        if self.source_text.starts_with('\u{feff}') { '\u{feff}'.len_utf8() } else { 0 }
    }

    fn is_fence(&self, offset: usize) -> bool {
        let line_start =
            self.source_text[..offset].rfind('\n').map_or(self.text_start(), |index| index + 1);
        if !self.source_text[line_start..offset].chars().all(char::is_whitespace) {
            return false;
        }

        let fence_end = offset + ASTRO_SPLIT.len();
        let line_end = self.source_text[fence_end..]
            .find('\n')
            .map_or(self.source_text.len(), |index| fence_end + index);

        self.source_text[fence_end..line_end].chars().all(char::is_whitespace)
    }

    /// In .astro files, you can add client-side JavaScript by adding one (or more) `<script>` tags.
    /// <https://docs.astro.build/en/guides/client-side-scripts/#using-script-in-astro>
    fn parse_scripts(&self, start: usize) -> Vec<JavaScriptSource> {
        let script_start_finder = Finder::new(SCRIPT_START);
        let script_end_finder = Finder::new(SCRIPT_END);
        let comment_start_finder = FinderRev::new(COMMENT_START);
        let comment_end_finder = Finder::new(COMMENT_END);

        let mut results = vec![];
        let mut pointer = start;

        loop {
            let js_end;
            // find opening "<script"
            if let Some(offset) = find_script_start(
                self.source_text,
                pointer,
                &script_start_finder,
                &comment_start_finder,
                &comment_end_finder,
            ) {
                pointer += offset;
            } else {
                break;
            }
            // find closing ">"
            let Some(offset) = find_script_closing_angle(self.source_text, pointer) else {
                break;
            };
            let script_opening_tag = &self.source_text[pointer..pointer + offset];
            let is_javascript_script = Self::is_javascript_script(script_opening_tag);

            pointer += offset + 1;
            let js_start = pointer;

            // check for the / of a self closing script tag
            if js_start.checked_sub(2).is_some_and(|slash_offset| {
                self.source_text.as_bytes().get(slash_offset) == Some(&b'/')
            }) {
                js_end = pointer;
            // find "</script>" if no self closing tag was found
            } else if let Some(offset) =
                script_end_finder.find(&self.source_text.as_bytes()[pointer..])
            {
                js_end = pointer + offset;
                pointer += offset + SCRIPT_END.len();
            } else {
                break;
            }

            if !is_javascript_script {
                continue;
            }

            // NOTE: loader checked that source_text.len() is less than u32::MAX
            #[expect(clippy::cast_possible_truncation)]
            results.push(JavaScriptSource::partial(
                SourceType::ts(),
                js_start as u32,
                js_end as u32,
            ));
        }
        results
    }

    fn is_javascript_script(content: &str) -> bool {
        match find_attribute(content, "type") {
            Some(AttributeValue::Empty) | None => true,
            Some(AttributeValue::Value(value)) => {
                let script_type = value.trim().split(';').next().unwrap_or("").trim();
                script_type.is_empty()
                    || [
                        "module",
                        "text/javascript",
                        "application/javascript",
                        "text/ecmascript",
                        "application/ecmascript",
                    ]
                    .iter()
                    .any(|allowed| script_type.eq_ignore_ascii_case(allowed))
            }
        }
    }
}

#[cfg(test)]
mod test {
    use std::{
        ffi::OsStr,
        io,
        path::{Path, PathBuf},
        sync::{Arc, Mutex, mpsc},
    };

    use oxc_allocator::Allocator;
    use oxc_diagnostics::{GraphicalReportHandler, GraphicalTheme};
    use oxc_parser::Source;
    use oxc_span::SourceType;
    use rustc_hash::FxHashMap;

    use crate::{
        AllowWarnDeny, ConfigStore, ConfigStoreBuilder, ExternalPluginStore, FixKind, LintFilter,
        LintOptions, LintService, LintServiceOptions, Linter, RuntimeFileSystem,
        loader::partial_loader::test_utils::SourcePart, suppression::DiffManager,
    };

    use super::AstroPartialLoader;

    struct MemoryAstroFs {
        path: PathBuf,
        source_text: Mutex<String>,
    }

    impl MemoryAstroFs {
        fn new(path: PathBuf, source_text: &str) -> Self {
            Self { path, source_text: Mutex::new(source_text.to_owned()) }
        }

        fn into_source_text(self) -> String {
            self.source_text.into_inner().unwrap()
        }
    }

    impl RuntimeFileSystem for MemoryAstroFs {
        fn read_source<'a>(
            &self,
            path: &Path,
            source_type: SourceType,
            allocator: &'a Allocator,
        ) -> io::Result<Source<'a>> {
            assert_eq!(path, self.path);
            let text = self.source_text.lock().unwrap();
            Ok(Source::from_str(&text, source_type, allocator))
        }

        fn write_file(&self, path: &Path, content: &str) -> io::Result<()> {
            assert_eq!(path, self.path);
            *self.source_text.lock().unwrap() = content.to_owned();
            Ok(())
        }
    }

    fn build_test_linter(rules: &[&'static str], fix: FixKind, report_unused: bool) -> Linter {
        let mut external_plugin_store = ExternalPluginStore::default();
        let mut builder = ConfigStoreBuilder::empty();
        for &rule in rules {
            builder = builder.with_filter(&LintFilter::new(AllowWarnDeny::Warn, rule).unwrap());
        }
        let config = ConfigStore::new(
            builder.build(&mut external_plugin_store).unwrap(),
            FxHashMap::default(),
            external_plugin_store,
        );
        let mut linter = Linter::new(LintOptions::default(), config, None).with_fix(fix);
        if report_unused {
            linter = linter.with_report_unused_directives(Some(AllowWarnDeny::Warn));
        }
        linter
    }

    /// Parse `source_text` as an `.astro` file, and get its JS/TS sections.
    fn parse_astro(source_text: &str) -> Vec<SourcePart<'_>> {
        SourcePart::collect(AstroPartialLoader::new(source_text).parse(), source_text)
    }

    #[test]
    fn test_parse_astro() {
        let source_text = r#"
        <h1>Welcome, world!</h1>

        <script>
            console.log("Hi");
        </script>
        "#;

        let sources = parse_astro(source_text);
        assert_eq!(sources.len(), 1);
        assert_eq!(sources[0].source_text.trim(), r#"console.log("Hi");"#);
        assert_eq!(sources[0].start, 51);
    }

    #[test]
    fn test_parse_astro_with_fontmatter() {
        let source_text = r#"
        ---
            const { message = 'Welcome, world!' } = Astro.props;
        ---

        <h1>Welcome, world!</h1>

        <script>
            console.log("Hi");
        </script>
        "#;

        let sources = parse_astro(source_text);
        assert_eq!(sources.len(), 2);
        assert_eq!(
            sources[0].source_text.trim(),
            "const { message = 'Welcome, world!' } = Astro.props;"
        );
        assert_eq!(sources[0].start, 12);
        assert_eq!(sources[1].source_text.trim(), r#"console.log("Hi");"#);
        assert_eq!(sources[1].start, 141);
    }

    #[test]
    fn test_parse_astro_with_inline_script() {
        let source_text = r#"
        <h1>Welcome, world!</h1>

        <script is:inline src="https://my-analytics.com/script.js"></script>

        <script>
            console.log("Hi");
        </script>
        "#;

        let sources = parse_astro(source_text);
        assert_eq!(sources.len(), 2);
        assert_eq!(sources[0].source_text, "");
        assert_eq!(sources[0].start, 102);
        assert_eq!(sources[1].source_text.trim(), r#"console.log("Hi");"#);
        assert_eq!(sources[1].start, 129);
    }

    #[test]
    fn test_script_inside_code_comment() {
        let source_text = r"
        <!-- <script>a</script> -->
        <!-- <script> -->
        <script>b</script>
        ";

        let sources = parse_astro(source_text);
        assert_eq!(sources.len(), 1);
        assert_eq!(sources[0].source_text, "b");
        assert_eq!(sources[0].start, 79);
    }

    #[test]
    fn test_parse_astro_with_inline_script_self_closing() {
        let source_text = r#"
        <h1>Welcome, world!</h1>

        <script is:inline src="https://my-analytics.com/script.js" />

        <script>
            console.log("Hi");
        </script>
        "#;

        let sources = parse_astro(source_text);
        assert_eq!(sources.len(), 2);
        assert_eq!(sources[0].source_text, "");
        assert_eq!(sources[0].start, 104);
        assert_eq!(sources[1].source_text.trim(), r#"console.log("Hi");"#);
        assert_eq!(sources[1].start, 122);
    }

    #[test]
    fn test_parse_astro_with_inline_script_self_closing_after_unicode() {
        let source_text = r#"
        <h1>日历</h1>

        <script is:inline src="https://my-analytics.com/script.js" />

        <script>
            console.log("Hi");
        </script>
        "#;

        let sources = parse_astro(source_text);
        assert_eq!(sources.len(), 2);
        assert_eq!(sources[0].source_text, "");
        assert_eq!(sources[1].source_text.trim(), r#"console.log("Hi");"#);
    }

    #[test]
    fn test_parse_astro_skips_non_javascript_script_type() {
        let source_text = r#"
        <script TYPE="importmap">
            {
                "imports": {
                    "swiper": "https://cdn.jsdelivr.net/npm/swiper@12/swiper-bundle.min.mjs"
                }
            }
        </script>

        <script type="application/ld+json">
            { "@context": "https://schema.org" }
        </script>

        <script type="module">
            console.log("Hi");
        </script>
        "#;

        let sources = parse_astro(source_text);
        assert_eq!(sources.len(), 1);
        assert_eq!(sources[0].source_text.trim(), r#"console.log("Hi");"#);
    }

    #[test]
    fn test_parse_astro_keeps_javascript_script_type() {
        let source_text = r#"
        <script type="text/javascript">
            console.log("text/javascript");
        </script>

        <script type="application/ecmascript; charset=utf-8">
            console.log("application/ecmascript");
        </script>
        "#;

        let sources = parse_astro(source_text);
        assert_eq!(sources.len(), 2);
        assert_eq!(sources[0].source_text.trim(), r#"console.log("text/javascript");"#);
        assert_eq!(sources[1].source_text.trim(), r#"console.log("application/ecmascript");"#);
    }

    #[test]
    fn test_parse_astro_frontmatter_with_later_js_separator() {
        let source_text = r#"
        ---
        const title = "hello";
        ---

        <div>{"---"}</div>

        <script>
            const marker = "---";
            console.log(marker);
        </script>
        "#;

        let sources = parse_astro(source_text);
        assert_eq!(sources.len(), 2);
        assert_eq!(sources[0].source_text.trim(), "const title = \"hello\";");
        assert_eq!(
            sources[1].source_text.trim(),
            "const marker = \"---\";\n            console.log(marker);"
        );
    }

    #[test]
    fn test_parse_astro_with_frontmatter_after_bom() {
        let lf = "\u{feff}---\nconst title = 1;\n---\n<h1>{title}</h1>\n";
        let sources = parse_astro(lf);
        assert_eq!(sources.len(), 1);
        assert_eq!(sources[0].source_text, "\nconst title = 1;\n");
        assert_eq!(sources[0].start, 6);

        let crlf = "\u{feff}---\r\nconst title = 1;\r\n---\r\n<h1>{title}</h1>\r\n";
        let sources = parse_astro(crlf);
        assert_eq!(sources.len(), 1);
        assert_eq!(sources[0].source_text, "\r\nconst title = 1;\r\n");
        assert_eq!(sources[0].start, 6);

        let same_line_whitespace = "\u{feff}  \t---\nconst title = 1;\n---\n<h1>{title}</h1>\n";
        let sources = parse_astro(same_line_whitespace);
        assert_eq!(sources.len(), 1);
        assert_eq!(sources[0].source_text, "\nconst title = 1;\n");
        assert_eq!(sources[0].start, 9);

        let leading_crlf_and_script = "\u{feff}\r\n  ---\r\nconst title = 1;\r\n---\r\n<h1>{title}</h1>\r\n<script>\r\nconsole.log(title);\r\n</script>\r\n";
        let sources = parse_astro(leading_crlf_and_script);
        assert_eq!(sources.len(), 2);
        assert_eq!(sources[0].source_text, "\r\nconst title = 1;\r\n");
        assert_eq!(sources[0].start, 10);
        assert_eq!(sources[1].source_text, "\r\nconsole.log(title);\r\n");
        assert_eq!(
            sources[1].start as usize,
            leading_crlf_and_script.find("<script>").unwrap() + "<script>".len()
        );

        let fence_after_html = "\u{feff}<h1>Title</h1>\n---\nconst title = 1;\n---\n<script>console.log(1);</script>\n";
        let sources = parse_astro(fence_after_html);
        assert_eq!(sources.len(), 1);
        assert_eq!(sources[0].source_text, "console.log(1);");
        assert_eq!(
            sources[0].start as usize,
            fence_after_html.find("<script>").unwrap() + "<script>".len()
        );
    }

    #[test]
    fn test_lint_astro_with_bom_offsets_and_disable_directives() {
        let source_text = concat!(
            "\u{feff}---\n",
            "// eslint-disable-next-line no-debugger\n",
            "debugger;\n",
            "debugger;\n",
            "// oxlint-disable-next-line no-debugger\n",
            "const title = 'hello';\n",
            "---\n",
            "<h1>{title}</h1>\n",
            "<script>\n",
            "  debugger;\n",
            "</script>\n",
        );

        let cwd = PathBuf::from("/project");
        let path = cwd.join("Component.astro");
        let fs = MemoryAstroFs::new(path.clone(), source_text);
        let paths = vec![Arc::<OsStr>::from(path.as_os_str())];

        let linter =
            build_test_linter(&["no-debugger", "no-irregular-whitespace"], FixKind::None, true);
        let service = LintService::new(linter, LintServiceOptions::new(cwd));

        let messages = service.run_source(&fs, paths.clone());
        let spans: Vec<&str> = messages
            .iter()
            .map(|msg| &source_text[msg.span.start as usize..msg.span.end as usize])
            .collect();
        assert_eq!(
            spans,
            vec!["debugger;", "debugger;", "// oxlint-disable-next-line no-debugger"]
        );

        let (tx, rx) = mpsc::channel();
        let diff_manager = Arc::new(DiffManager::new(Arc::default(), false, true, false));
        service.run::<false>(&fs, paths, &tx, &diff_manager, None);
        drop(tx);

        let handler = GraphicalReportHandler::new_themed(GraphicalTheme::none());
        let mut rendered = String::new();
        for batch in rx {
            for err in batch {
                handler.render_report(&mut rendered, err.as_ref()).unwrap();
            }
        }
        assert!(rendered.contains("Component.astro:4:1"), "rendered:\n{rendered}");
        assert!(rendered.contains("Component.astro:5:1"), "rendered:\n{rendered}");
        assert!(rendered.contains("Component.astro:10:3"), "rendered:\n{rendered}");
    }

    #[test]
    fn test_fix_astro_with_bom() {
        let before = concat!(
            "\u{feff}---\n",
            "// oxlint-disable-next-line no-debugger\n",
            "// eslint-disable-next-line prefer-const\n",
            "let keepLet = 1;\n",
            "let fixFrontmatter = 2;\n",
            "console.log(keepLet, fixFrontmatter);\n",
            "---\n",
            "<h1>{fixFrontmatter}</h1>\n",
            "<script>\n",
            "let fixScript = 3;\n",
            "console.log(fixScript);\n",
            "</script>\n",
        );
        let expected = concat!(
            "\u{feff}---\n",
            "// eslint-disable-next-line prefer-const\n",
            "let keepLet = 1;\n",
            "const fixFrontmatter = 2;\n",
            "console.log(keepLet, fixFrontmatter);\n",
            "---\n",
            "<h1>{fixFrontmatter}</h1>\n",
            "<script>\n",
            "const fixScript = 3;\n",
            "console.log(fixScript);\n",
            "</script>\n",
        );

        let cwd = PathBuf::from("/project");
        let path = cwd.join("Component.astro");
        let fs = MemoryAstroFs::new(path.clone(), before);
        let paths = vec![Arc::<OsStr>::from(path.as_os_str())];
        let diff_manager = Arc::new(DiffManager::new(Arc::default(), false, true, false));

        let linter = build_test_linter(&["prefer-const", "no-debugger"], FixKind::SafeFix, true);
        let service = LintService::new(linter, LintServiceOptions::new(cwd.clone()));
        let (tx, _rx) = mpsc::channel();
        service.run::<false>(&fs, paths, &tx, &diff_manager, None);
        assert_eq!(fs.into_source_text(), expected);

        let before_crlf = "\u{feff}\r\n---\r\nlet title = 1;\r\nconsole.log(title);\r\n---\r\n<h1>{title}</h1>\r\n";
        let expected_crlf = "\u{feff}\r\n---\r\nconst title = 1;\r\nconsole.log(title);\r\n---\r\n<h1>{title}</h1>\r\n";
        let fs_crlf = MemoryAstroFs::new(path.clone(), before_crlf);
        let paths_crlf = vec![Arc::<OsStr>::from(path.as_os_str())];
        let linter_crlf = build_test_linter(&["prefer-const"], FixKind::SafeFix, false);
        let service_crlf = LintService::new(linter_crlf, LintServiceOptions::new(cwd));
        let (tx_crlf, _rx_crlf) = mpsc::channel();
        service_crlf.run::<false>(&fs_crlf, paths_crlf, &tx_crlf, &diff_manager, None);
        assert_eq!(fs_crlf.into_source_text(), expected_crlf);
    }
}
