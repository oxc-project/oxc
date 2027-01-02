#![expect(
    clippy::allow_attributes,
    clippy::dbg_macro,
    clippy::explicit_into_iter_loop,
    clippy::items_after_statements,
    clippy::large_enum_variant,
    clippy::large_stack_arrays,
    clippy::match_like_matches_macro,
    clippy::match_same_arms,
    clippy::needless_pass_by_value,
    clippy::ptr_cast_constness,
    clippy::ptr_offset_by_literal,
    clippy::ref_as_ptr,
    clippy::undocumented_unsafe_blocks
)]

mod alloc_fill;
mod alloc_with;
mod capacity;
mod parent_alloc;
mod quickcheck;
mod quickchecks;
mod tests;

fn main() {}
