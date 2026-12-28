mod external_linter;

#[cfg(all(target_pointer_width = "64", target_endian = "little"))]
pub mod fix;

#[cfg(all(target_pointer_width = "64", target_endian = "little"))]
pub mod parse;

pub use external_linter::{
    attach_plugin_thread_worker, cleanup_plugin_thread_session, create_external_linter,
};
