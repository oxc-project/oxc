use schemars::JsonSchema;
use serde::Deserialize;

use oxc_react_compiler::{ErrorCategory, ExhaustiveEffectDepsMode};

use crate::{
    context::{ContextHost, LintContext},
    rule::{DefaultRuleConfig, Rule},
    utils::{ReactCompilerEnvOptions, run_react_compiler_rule, should_run_react_compiler},
};

/// Which half of the effect dependency validation to report. Mirrors the
/// React Compiler's `ExhaustiveEffectDepsMode` values selectable through
/// `validateExhaustiveEffectDependencies`, excluding `off`, which is
/// expressed by turning the rule off.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum ExhaustiveEffectDependenciesMode {
    /// Report both missing and extraneous dependencies.
    #[default]
    All,
    /// Report only dependencies the effect reads but does not list.
    MissingOnly,
    /// Report only dependencies the effect lists but does not read.
    ExtraOnly,
}

impl From<ExhaustiveEffectDependenciesMode> for ExhaustiveEffectDepsMode {
    fn from(mode: ExhaustiveEffectDependenciesMode) -> Self {
        match mode {
            ExhaustiveEffectDependenciesMode::All => Self::All,
            ExhaustiveEffectDependenciesMode::MissingOnly => Self::MissingOnly,
            ExhaustiveEffectDependenciesMode::ExtraOnly => Self::ExtraOnly,
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct ExhaustiveEffectDependenciesConfig {
    /// Which half of the validation to report: `"all"` (default),
    /// `"missing-only"`, or `"extra-only"`.
    mode: ExhaustiveEffectDependenciesMode,
}

#[derive(Debug, Default, Clone)]
pub struct ExhaustiveEffectDependencies(Box<ExhaustiveEffectDependenciesConfig>);

declare_react_compiler_lint!(
    /// ### What it does
    ///
    /// Validates that effect dependency arrays are exhaustive and contain no
    /// extraneous values.
    ///
    unlinked_upstream = "exhaustive-effect-dependencies",
    ///
    /// ### Why is this bad?
    ///
    /// Missing effect dependencies capture stale values from a previous
    /// render; extraneous dependencies re-fire the effect needlessly.
    ///
    /// ### Options
    ///
    /// #### `mode`
    ///
    /// Which half of the validation to report. Pair `"extra-only"` with
    /// `react-hooks/exhaustive-deps` to keep only the findings that rule does
    /// not cover, or `"missing-only"` for effects that use a dependency as a
    /// trigger on purpose.
    ///
    /// - `"all"` (default): report both missing and extraneous dependencies.
    /// - `"missing-only"`: report only dependencies the effect reads but does not list.
    /// - `"extra-only"`: report only dependencies the effect lists but does not read.
    ///
    /// ```json
    /// { "react/exhaustive-effect-dependencies": ["error", { "mode": "extra-only" }] }
    /// ```
    ExhaustiveEffectDependencies,
    react,
    suspicious,
    config = ExhaustiveEffectDependenciesConfig,
    version = "1.79.0",
    short_description =
        "Validates that effect dependencies are exhaustive, without extraneous values.",
);

impl Rule for ExhaustiveEffectDependencies {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<ExhaustiveEffectDependenciesConfig>::from_value(value)
            .map(|config| Self(Box::new(config.into_inner())))
    }

    fn run_once(&self, ctx: &LintContext) {
        run_react_compiler_rule(ctx, ErrorCategory::EffectExhaustiveDependencies);
    }

    fn should_run(&self, ctx: &ContextHost) -> bool {
        should_run_react_compiler(ctx)
    }
}

impl ExhaustiveEffectDependencies {
    /// The environment additions this rule's options contribute to the shared
    /// React Compiler run.
    pub(crate) fn react_compiler_env_options(&self) -> ReactCompilerEnvOptions {
        ReactCompilerEnvOptions {
            effect_deps_mode: Some(self.0.mode.into()),
            ..ReactCompilerEnvOptions::default()
        }
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        (
            "
function Component(props) {
  return <div>{props.text}</div>;
}
",
            None,
        ),
        (
            "
import {useEffect} from 'react';
function Component({value}) {
  useEffect(() => {
    log(value);
  }, [value]);
}
",
            None,
        ),
        // mode: extra-only silences the missing dependency.
        (
            "
import {useEffect} from 'react';
function Component({value}) {
  useEffect(() => {
    log(value);
  }, []);
}
",
            Some(serde_json::json!([{ "mode": "extra-only" }])),
        ),
        // mode: missing-only silences the extraneous dependency.
        (
            "
import {useEffect} from 'react';
function Component({value, extra}) {
  useEffect(() => {
    log(value);
  }, [value, extra]);
}
",
            Some(serde_json::json!([{ "mode": "missing-only" }])),
        ),
    ];

    let fail = vec![
        // Missing dependency.
        (
            "
import {useEffect} from 'react';
function Component({value}) {
  useEffect(() => {
    log(value);
  }, []);
}
",
            None,
        ),
        // Extraneous dependency.
        (
            "
import {useEffect} from 'react';
function Component({value, extra}) {
  useEffect(() => {
    log(value);
  }, [value, extra]);
}
",
            None,
        ),
        // mode: all (the default) reports both halves.
        (
            "
import {useEffect} from 'react';
function Component({value, extra}) {
  useEffect(() => {
    log(value);
  }, [value, extra]);
}
",
            Some(serde_json::json!([{ "mode": "all" }])),
        ),
        // mode: extra-only keeps the extraneous finding.
        (
            "
import {useEffect} from 'react';
function Component({value, extra}) {
  useEffect(() => {
    log(value);
  }, [value, extra]);
}
",
            Some(serde_json::json!([{ "mode": "extra-only" }])),
        ),
        // mode: missing-only keeps the missing finding.
        (
            "
import {useEffect} from 'react';
function Component({value}) {
  useEffect(() => {
    log(value);
  }, []);
}
",
            Some(serde_json::json!([{ "mode": "missing-only" }])),
        ),
    ];

    Tester::new(
        ExhaustiveEffectDependencies::NAME,
        ExhaustiveEffectDependencies::PLUGIN,
        pass,
        fail,
    )
    .test_and_snapshot();
}
