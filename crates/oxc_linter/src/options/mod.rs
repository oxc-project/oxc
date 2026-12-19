use crate::{FrameworkFlags, fixer::FixKind};

mod allow_warn_deny;
mod filter;

pub use allow_warn_deny::AllowWarnDeny;
pub use filter::{InvalidFilterKind, LintFilter, LintFilterKind};

/// Subset of options used directly by the linter.
#[derive(Debug, Default, Clone, Copy)]
#[cfg_attr(test, derive(PartialEq, Eq))]
pub struct LintOptions {
    pub fix: FixKind,
    /// Remove unused disable directives (both `oxlint-` and `eslint-` prefixed),
    /// independently of `fix`.
    pub fix_unused_disable_directives: bool,
    pub framework_hints: FrameworkFlags,
    pub report_unused_directive: Option<AllowWarnDeny>,
    // If true, the linter will create "ignore this section / line" fixes for all diagnostics
    pub with_ignore_fixes: bool,
}

impl LintOptions {
    /// The kinds of fixes that may be applied when removing unused disable directives.
    pub fn unused_directives_fix_kind(self) -> FixKind {
        if self.fix_unused_disable_directives {
            self.fix | FixKind::SafeFixOrSuggestion
        } else {
            self.fix
        }
    }
}
