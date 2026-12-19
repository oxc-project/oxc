use std::borrow::Cow;

use oxc_diagnostics::{LabeledSpan, Labels, OxcDiagnostic};

use super::{DiagnosticAction, ErrorCategory, LintDiagnostic};
use oxc_diagnostics::Severity;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CompilerDiagnostic {
    pub category: ErrorCategory,
    pub message: Cow<'static, str>,
    pub labels: Labels,
    pub help_override: Option<Cow<'static, str>>,
    pub note_override: Option<Cow<'static, str>>,
}

/// Keep pass results small even when a diagnostic has multiple labels.
pub(crate) type Diagnostic = Box<CompilerDiagnostic>;
pub(crate) type Diagnostics = Vec<Diagnostic>;

impl From<Diagnostic> for Diagnostics {
    fn from(diagnostic: Diagnostic) -> Self {
        vec![diagnostic]
    }
}

#[cold]
pub(crate) fn diagnostic(
    category: ErrorCategory,
    reason: impl Into<Cow<'static, str>>,
) -> Diagnostic {
    Box::new(CompilerDiagnostic {
        category,
        message: reason.into(),
        labels: Labels::new(),
        help_override: None,
        note_override: None,
    })
}

impl CompilerDiagnostic {
    pub fn with_help(mut self: Box<Self>, help: impl Into<Cow<'static, str>>) -> Box<Self> {
        self.help_override = Some(help.into());
        self
    }

    pub fn with_note(mut self: Box<Self>, note: impl Into<Cow<'static, str>>) -> Box<Self> {
        self.note_override = Some(note.into());
        self
    }

    pub fn with_label(self: Box<Self>, label: impl Into<LabeledSpan>) -> Box<Self> {
        self.with_labels([label])
    }

    pub fn with_labels<L: Into<LabeledSpan>>(
        mut self: Box<Self>,
        labels: impl IntoIterator<Item = L>,
    ) -> Box<Self> {
        self.labels = labels.into_iter().map(Into::into).collect();
        self
    }

    pub fn and_labels<L: Into<LabeledSpan>>(
        mut self: Box<Self>,
        labels: impl IntoIterator<Item = L>,
    ) -> Box<Self> {
        self.labels.extend(labels.into_iter().map(Into::into));
        self
    }

    pub fn help(&self) -> &str {
        self.help_override.as_deref().unwrap_or_else(|| self.category.default_help())
    }

    pub fn note(&self) -> &str {
        self.note_override.as_deref().unwrap_or_else(|| self.category.default_note())
    }

    #[cold]
    pub(super) fn into_oxc(self, action: DiagnosticAction) -> OxcDiagnostic {
        let category = self.category;
        let mut diagnostic = OxcDiagnostic::error(self.message)
            .with_severity(match action {
                DiagnosticAction::ReportWarning => Severity::Warning,
                DiagnosticAction::ReportError
                | DiagnosticAction::Bailout
                | DiagnosticAction::AbortFile => Severity::Error,
            })
            .with_error_code(ErrorCategory::CODE_SCOPE, category.as_str())
            .with_help(self.help_override.unwrap_or_else(|| category.default_help().into()))
            .with_url(category.documentation_url());
        diagnostic.note = self.note_override.or_else(|| Some(category.default_note().into()));
        diagnostic.labels = self.labels;
        diagnostic
    }
}

pub(crate) type FileDiagnostics = Vec<FileDiagnostic>;

#[derive(Debug)]
pub(crate) enum FileDiagnostic {
    React(Diagnostic, DiagnosticAction),
    /// Semantic analysis of an outlined function supplies its own code and severity.
    Semantic(OxcDiagnostic),
}

impl FileDiagnostic {
    pub fn bailout_reason(&self, outcome: DiagnosticAction) -> Option<&str> {
        match self {
            Self::React(diagnostic, action)
                if *action == outcome && outcome >= DiagnosticAction::Bailout =>
            {
                Some(&diagnostic.message)
            }
            _ => None,
        }
    }

    pub fn into_oxc(self) -> OxcDiagnostic {
        match self {
            Self::React(diagnostic, action) => diagnostic.into_oxc(action),
            Self::Semantic(diagnostic) => diagnostic,
        }
    }

    pub fn into_lint(self) -> LintDiagnostic {
        let category = match &self {
            Self::React(diagnostic, _) => diagnostic.category,
            Self::Semantic(_) => ErrorCategory::Invariant,
        };
        LintDiagnostic { category, diagnostic: self.into_oxc() }
    }
}
