use std::{ffi::OsStr, hash, path::Path};

use bitflags::bitflags;

#[cfg(not(test))]
use crate::ModuleRecord;

bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct FrameworkFlags: u32 {
        // front-end frameworks

        /// Uses [React](https://reactjs.org/).
        ///
        /// May be part of a meta-framework like Next.js.
        const React = 1 << 0;
        /// Uses [Preact](https://preactjs.com/).
        const Preact = 1 << 1;
        /// Uses [Next.js](https://nextjs.org/).
        const NextOnly = 1 << 2;
        const Next = Self::NextOnly.bits() | Self::React.bits();
        const JsxLike = Self::React.bits() | Self::Preact.bits() | Self::Next.bits();

        const Vue = 1 << 3;
        const NuxtOnly = 1 << 4;
        const Nuxt = Self::NuxtOnly.bits() | Self::Vue.bits();

        const Angular = 1 << 5;

        const Svelte = 1 << 6;
        const SvelteKitOnly = 1 << 7;
        const SvelteKit = Self::SvelteKitOnly.bits() | Self::Svelte.bits();

        const Astro = 1 << 8;

        // Testing frameworks
        const Jest = 1 << 9;
        const Vitest = 1 << 10;
        const OtherTest = 1 << 11;
        /// Flag for if any test frameworks are used, such as Jest or Vitest.
        const Test = Self::Jest.bits() | Self::Vitest.bits() | Self::OtherTest.bits();
    }
}

impl Default for FrameworkFlags {
    #[inline]
    fn default() -> Self {
        Self::empty()
    }
}
impl hash::Hash for FrameworkFlags {
    #[inline]
    fn hash<H: hash::Hasher>(&self, state: &mut H) {
        state.write_u32(self.bits());
    }
}

impl FrameworkFlags {
    #[inline]
    pub const fn is_test(self) -> bool {
        self.intersects(Self::Test)
    }

    #[inline]
    pub const fn is_vitest(self) -> bool {
        self.contains(Self::Vitest)
    }

    #[inline]
    pub const fn is_jest(self) -> bool {
        self.contains(Self::Jest)
    }
}

fn file_stem_suffix(path: &Path) -> Option<&str> {
    path.file_name().and_then(OsStr::to_str)?.split('.').rev().nth(1)
}

/// <https://jestjs.io/docs/configuration#testmatch-arraystring>
pub fn is_jestlike_file(path: &Path) -> bool {
    if path.components().any(|c| match c {
        std::path::Component::Normal(p) => p == OsStr::new("__tests__"),
        _ => false,
    }) {
        return true;
    }

    matches!(file_stem_suffix(path), Some("test" | "spec"))
}

/// <https://vitest.dev/guide/testing-types.html>
pub fn is_vitestlike_file(path: &Path) -> bool {
    matches!(file_stem_suffix(path), Some("test-d" | "spec-d"))
}

#[cfg(not(test))]
pub fn has_vitest_imports(module_record: &ModuleRecord) -> bool {
    module_record.import_entries.iter().any(|entry| {
        let name = entry.module_request.name();
        name == "vitest"
            || name == "vite-plus/test"
            || name == "@effect/vitest"
            || name == "@rstest/core"
    })
}

#[cfg(not(test))]
pub fn has_jest_imports(module_record: &ModuleRecord) -> bool {
    module_record.import_entries.iter().any(|entry| entry.module_request.name() == "@jest/globals")
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]

pub enum FrameworkOptions {
    Default,  // default
    VueSetup, // context is inside `<script setup>`
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{is_jestlike_file, is_vitestlike_file};

    #[test]
    fn test_is_jestlike_file() {
        assert!(is_jestlike_file(Path::new("foo.test.ts")));
        assert!(is_jestlike_file(Path::new("foo.spec.tsx")));
        assert!(is_jestlike_file(Path::new("src/__tests__/foo.ts")));
        assert!(!is_jestlike_file(Path::new("foo.ts")));
        assert!(!is_jestlike_file(Path::new("foo.test-d.ts")));
        assert!(!is_jestlike_file(Path::new("foo.spec-d.ts")));
    }

    #[test]
    fn test_is_vitestlike_file() {
        assert!(is_vitestlike_file(Path::new("types.test-d.ts")));
        assert!(is_vitestlike_file(Path::new("types.spec-d.ts")));
        assert!(is_vitestlike_file(Path::new("types.test-d.mts")));
        assert!(is_vitestlike_file(Path::new("types.spec-d.cts")));
        assert!(is_vitestlike_file(Path::new("types.test-d.tsx")));
        assert!(!is_vitestlike_file(Path::new("types.d.ts")));
        assert!(!is_vitestlike_file(Path::new("types.test-d.d.ts")));
        assert!(!is_vitestlike_file(Path::new("types.test.ts")));
        assert!(!is_vitestlike_file(Path::new("types.ts")));
    }
}
