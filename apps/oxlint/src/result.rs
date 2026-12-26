use std::process::{ExitCode, Termination};

#[derive(Debug)]
pub enum CliRunResult {
    None,
    JsPluginWorkspaceSetupFailed,
    InvalidOptionConfig,
    InvalidOptionTsConfig,
    InvalidOptionTypeCheckWithoutTypeAware,
    InvalidOptionTypeCheckOnlyWithFix,
    InvalidOptionTypeCheckOnlyWithSuppressionUpdate,
    InvalidOptionSeverityWithoutFilter,
    InvalidOptionSeverityWithoutPluginName,
    InvalidOptionSeverityWithoutRuleName,
    LintSucceeded,
    LintFoundErrors,
    LintUnprunedSuppressions,
    LintMaxWarningsExceeded,
    LintNoWarningsAllowed,
    LintNoFilesFound,
    FixedFilesReportFailed,
    PrintConfigResult,
    ConfigFileInitFailed,
    ConfigFileInitSucceeded,
    TsGoLintError,
}

impl CliRunResult {
    /// A completed lint run can still have unfixed diagnostics.
    pub(crate) fn lint_completed(&self) -> bool {
        matches!(
            self,
            Self::LintSucceeded
                | Self::LintFoundErrors
                | Self::LintUnprunedSuppressions
                | Self::LintMaxWarningsExceeded
                | Self::LintNoWarningsAllowed
                | Self::LintNoFilesFound
        )
    }
}

impl Termination for CliRunResult {
    fn report(self) -> ExitCode {
        match self {
            Self::None
            | Self::PrintConfigResult
            | Self::ConfigFileInitSucceeded
            | Self::LintSucceeded => ExitCode::SUCCESS,
            Self::ConfigFileInitFailed
            | Self::FixedFilesReportFailed
            | Self::JsPluginWorkspaceSetupFailed
            | Self::LintFoundErrors
            | Self::LintNoFilesFound
            | Self::LintNoWarningsAllowed
            | Self::LintMaxWarningsExceeded
            | Self::InvalidOptionConfig
            | Self::InvalidOptionTsConfig
            | Self::InvalidOptionTypeCheckWithoutTypeAware
            | Self::InvalidOptionTypeCheckOnlyWithFix
            | Self::InvalidOptionTypeCheckOnlyWithSuppressionUpdate
            | Self::InvalidOptionSeverityWithoutFilter
            | Self::InvalidOptionSeverityWithoutPluginName
            | Self::InvalidOptionSeverityWithoutRuleName
            | Self::LintUnprunedSuppressions
            | Self::TsGoLintError => ExitCode::FAILURE,
        }
    }
}
