use std::{cell::RefCell, fmt::Write, rc::Rc};

use oxc_str::CompactStr;

use rustc_hash::FxHashSet;
use serde::Serialize;

use oxc_diagnostics::{
    Error, JSONReportHandler,
    reporter::{DiagnosticReporter, DiagnosticResult},
};
use oxc_linter::{RuleCategory, rules::RULES};

use crate::output_formatter::InternalFormatter;

#[derive(Debug, Default)]
pub struct JsonOutputFormatter {
    reporter: JsonReporter,
}

impl InternalFormatter for JsonOutputFormatter {
    fn is_machine_readable(&self) -> bool {
        true
    }

    fn all_rules(&self, _enabled_rules: FxHashSet<(&str, &str)>) -> Option<String> {
        #[derive(Debug, Serialize)]
        struct RuleInfoJson<'a> {
            scope: &'a str,
            value: &'a str,
            category: RuleCategory,
            #[cfg(feature = "ruledocs")]
            version: &'a str,
            type_aware: bool,
            fix: String,
            default: bool,
            recommended: bool,
            docs_url: CompactStr,
        }

        // Determine which rules are turned on by default (same logic as RuleTable)
        let default_plugin_names = ["eslint", "unicorn", "typescript", "oxc"];
        let default_rules: FxHashSet<(&'static str, &'static str)> = RULES
            .iter()
            .filter(|rule| {
                rule.category() == RuleCategory::Correctness
                    && default_plugin_names.contains(&rule.plugin_name())
            })
            .map(|rule| (rule.plugin_name(), rule.name()))
            .collect();

        let mut rules_info: Vec<_> = RULES
            .iter()
            .map(|rule| RuleInfoJson {
                scope: rule.plugin_name(),
                value: rule.name(),
                category: rule.category(),
                #[cfg(feature = "ruledocs")]
                version: rule.version(),
                type_aware: rule.is_tsgolint_rule(),
                fix: rule.fix().to_string(),
                default: default_rules.contains(&(rule.plugin_name(), rule.name())),
                recommended: rule.is_recommended(),
                docs_url: format!(
                    "https://oxc.rs/docs/guide/usage/linter/rules/{}/{}.html",
                    rule.plugin_name(),
                    rule.name()
                )
                .into(),
            })
            .collect();

        rules_info.sort_unstable_by_key(|rule| (rule.scope, rule.value));

        Some(serde_json::to_string_pretty(&rules_info).expect("Failed to serialize"))
    }

    fn lint_command_info(&self, lint_command_info: &super::LintCommandInfo) -> Option<String> {
        let mut output = String::from(r#"{ "diagnostics": ["#);
        let handler = JSONReportHandler::new();
        for (index, diagnostic) in self.reporter.0.take().into_iter().enumerate() {
            if index != 0 {
                output.push_str(",\n");
            }
            handler.render_report(&mut output, diagnostic.as_ref()).unwrap();
        }
        let number_of_rules =
            lint_command_info.number_of_rules.map_or("null".to_string(), |x| x.to_string());
        let start_time = lint_command_info.start_time.as_secs_f64();

        write!(
            output,
            r#"],
              "number_of_files": {},
              "number_of_rules": {},
              "threads_count": {},
              "start_time": {}
            }}
            "#,
            lint_command_info.number_of_files,
            number_of_rules,
            lint_command_info.threads_count,
            start_time,
        )
        .unwrap();
        Some(output)
    }

    fn get_diagnostic_reporter(&self) -> Box<dyn DiagnosticReporter> {
        Box::new(self.reporter.clone())
    }
}

#[derive(Clone, Debug, Default)]
struct JsonReporter(Rc<RefCell<Vec<Error>>>);

impl DiagnosticReporter for JsonReporter {
    fn supports_minified_file_fallback(&self) -> bool {
        false
    }

    fn finish(&mut self, _: &DiagnosticResult) -> Option<String> {
        None
    }

    fn render_error(&mut self, error: Error) -> Option<String> {
        self.0.borrow_mut().push(error);
        None
    }
}

#[cfg(test)]
mod test {
    use std::time::Duration;

    use oxc_diagnostics::{NamedSource, OxcDiagnostic, reporter::DiagnosticResult};
    use oxc_span::Span;

    use crate::output_formatter::{
        InternalFormatter, LintCommandInfo, OxlintSuppressionFileAction, json::JsonOutputFormatter,
    };

    #[test]
    fn reporter() {
        let formatter = JsonOutputFormatter::default();

        let error = OxcDiagnostic::warn("error message")
            .with_label(Span::new(0, 8))
            .with_source_code(NamedSource::new("file://test.ts", "debugger;"));

        let mut diagnostic_reporter = formatter.get_diagnostic_reporter();
        let first_result = diagnostic_reporter.render_error(error);

        assert!(first_result.is_none());

        let second_result = diagnostic_reporter.finish(&DiagnosticResult::default());

        assert!(second_result.is_none());
        let info = LintCommandInfo {
            number_of_files: 0,
            number_of_rules: Some(0),
            start_time: Duration::new(0, 0),
            threads_count: 1,
            oxlint_suppression_file_action: OxlintSuppressionFileAction::None,
            rule_timings: None,
        };
        let output = formatter.lint_command_info(&info).unwrap();
        assert_eq!(
            &output,
            "{ \"diagnostics\": [{\"message\": \"error message\",\"severity\": \"warning\",\"filename\": \"file://test.ts\",\"labels\": [{\"span\": {\"offset\": 0,\"length\": 8,\"line\": 1,\"column\": 1}}]}],\n              \"number_of_files\": 0,\n              \"number_of_rules\": 0,\n              \"threads_count\": 1,\n              \"start_time\": 0\n            }\n            "
        );

        let output = formatter.lint_command_info(&info).unwrap();
        let json: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(json["diagnostics"], serde_json::json!([]));

        for message in ["first", "second"] {
            diagnostic_reporter.render_error(OxcDiagnostic::warn(message).into());
        }
        let output = formatter.lint_command_info(&info).unwrap();
        let json: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(json["diagnostics"][0]["message"], "first");
        assert_eq!(json["diagnostics"][1]["message"], "second");
    }
}
