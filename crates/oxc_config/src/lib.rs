//! Shared configuration utilities for Oxc command-line tools.

mod discovery;
mod glob_set;
mod ignore_patterns;
mod no_ignore;
mod path_glob;
mod walk;

pub use discovery::{
    ConfigConflict, ConfigDiscovery, DiscoveredConfigFile, is_js_config_path, vp_version,
};
pub use glob_set::{GlobSet, validate_glob_pattern};
pub use ignore_patterns::validate_ignore_pattern;
pub use no_ignore::NoIgnoreKinds;
#[cfg(feature = "bpaf")]
pub use no_ignore::no_ignore_kinds;
pub use path_glob::{PathGlob, strip_dot_slash};
pub use walk::{GitignoreChecker, all_paths_have_vcs_boundary, configure_walk_builder};
