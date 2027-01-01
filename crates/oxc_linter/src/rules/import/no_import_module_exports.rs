use std::path::{Path, PathBuf};

use oxc_ast::{AstKind, ast::Expression};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::Span;
use oxc_str::CompactStr;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
};

fn no_import_module_exports_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Do not use `import` in a module that exports with CommonJS")
        .with_help("Use ESM `export` instead of `module.exports` or `exports`")
        .with_label(span)
}

#[derive(Debug, Default, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
#[schemars(rename_all = "camelCase", deny_unknown_fields)]
pub struct NoImportModuleExportsConfig {
    /// Glob patterns of files where mixing is allowed.
    exceptions: Vec<CompactStr>,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize, JsonSchema)]
pub struct NoImportModuleExports(Box<NoImportModuleExportsConfig>);

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Reports the use of import declarations with CommonJS exports in any module
    /// except the package entry point.
    ///
    /// ### Why is this bad?
    ///
    /// Mixing ESM imports with CommonJS exports (`module.exports`, `exports.x`) can cause
    /// issues with bundlers and tree-shaking, and makes the module system inconsistent.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// import { stuff } from 'starwars'
    /// module.exports = thing
    ///
    /// import * as allThings from 'starwars'
    /// exports.bar = thing
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// import { stuff } from 'starwars'
    /// export default thing
    ///
    /// const thing = require('thing')
    /// module.exports = thing
    /// ```
    NoImportModuleExports,
    import,
    restriction,
    config = NoImportModuleExportsConfig,
    version = "next",
    short_description = "Disallow imports with CommonJS exports in non-entry modules.",
);

impl Rule for NoImportModuleExports {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run_once(&self, ctx: &LintContext<'_>) {
        let imports = ctx
            .nodes()
            .iter()
            .filter_map(|node| match node.kind() {
                AstKind::ImportDeclaration(import) if !import.import_kind.is_type() => {
                    Some(import.span)
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        if imports.is_empty() || !uses_commonjs_exports(ctx) {
            return;
        }

        let path = ctx.file_path();
        let path_str = path.to_string_lossy();
        if self.0.exceptions.iter().any(|glob| fast_glob::glob_match(glob.as_str(), &*path_str))
            || entry_point(path).is_some_and(|entry| entry == path)
        {
            return;
        }

        for span in imports {
            ctx.diagnostic(no_import_module_exports_diagnostic(span));
        }
    }
}

/// Whether the file accesses a member of the CommonJS `module` or `exports` globals.
fn uses_commonjs_exports(ctx: &LintContext<'_>) -> bool {
    let unresolved = ctx.scoping().root_unresolved_references();
    if !unresolved.contains_key("module") && !unresolved.contains_key("exports") {
        return false;
    }
    ctx.nodes().iter().any(|node| {
        let Some(member) = node.kind().as_member_expression_kind() else {
            return false;
        };
        let Expression::Identifier(object) = member.object() else {
            return false;
        };
        matches!(object.name.as_str(), "module" | "exports")
            && ctx.scoping().get_reference(object.reference_id()).symbol_id().is_none()
    })
}

/// Entry point of the package owning `file`: `main` of the closest `package.json`, or `index`.
fn entry_point(file: &Path) -> Option<PathBuf> {
    let (dir, text) = file
        .ancestors()
        .skip(1)
        .find_map(|dir| Some((dir, std::fs::read_to_string(dir.join("package.json")).ok()?)))?;
    let json: serde_json::Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
    let main = json.get("main").and_then(serde_json::Value::as_str).unwrap_or("index");
    let main = dir.join(main.trim_start_matches("./"));
    // `file` may not be on disk yet (unsaved editor buffers), so compare instead of probing.
    let is_script = file.extension().is_some_and(|ext| ext == "js" || ext == "cjs");
    let stem = file.with_extension("");
    let matches = |target: &Path| file == target || (is_script && stem == target);
    // Like Node, fall back to `index` when `main` points nowhere, e.g. before a build.
    let mut main_script = main.clone().into_os_string();
    main_script.push(".js");
    let main_missing = !main.exists() && !Path::new(&main_script).exists();
    if matches(&main)
        || matches(&main.join("index"))
        || (main_missing && matches(&dir.join("index")))
    {
        return Some(file.to_path_buf());
    }
    None
}

#[test]
fn test() {
    use serde_json::json;

    use crate::tester::Tester;

    let pass = vec![
        ("import { stuff } from 'starwars'\nexport default thing", None),
        ("import * as allThings from 'starwars'\nexport { bar }", None),
        ("module.exports = thing", None),
        ("exports.bar = thing", None),
        ("const thing = require('thing')\nmodule.exports = thing", None),
        ("const mod = import('./mod')\nmodule.exports = thing", None),
        ("import type { foo } from 'bar'\nmodule.exports = thing", None),
        ("import thing from 'otherthing'\nconsole.log(thing.module.exports)", None),
        ("import { module } from 'qunit'\nmodule.skip('A test', function () {})", None),
        ("import exports from 'bar'\nexports.foo = 1", None),
        ("import a from 'a'\nfunction f(module) { module.exports = a }", None),
        ("import a from 'a'\nfunction f() { const exports = {}; exports.x = a }", None),
        (
            "import foo from 'path'\nmodule.exports = foo",
            Some(json!([{ "exceptions": ["**/importer.ts"] }])),
        ),
        ("", None),
    ];

    let fail = vec![
        ("import { stuff } from 'starwars'\nmodule.exports = thing", None),
        ("import * as allThings from 'starwars'\nexports.bar = thing", None),
        ("import thing from 'starwars'\nconst baz = module.exports = thing", None),
        ("import foo from 'bar'\nexports.default = foo", None),
        ("import foo from 'bar'\nmodule.exports.foo = foo", None),
        ("import foo from 'bar'\nmodule['exports'] = foo", None),
        ("import foo from 'bar'\nconsole.log(module.id)", None),
        ("module.exports = foo\nimport foo from 'bar'", None),
        ("import a from 'a'\nimport b from 'b'\nmodule.exports = c", None),
        ("import a from 'a'\nfunction f() { exports.x = a }", None),
        ("import '../x'\nmodule.exports = 1", None),
        (
            "import foo from 'path'\nmodule.exports = foo",
            Some(json!([{ "exceptions": ["**/other.js"] }])),
        ),
    ];

    Tester::new(NoImportModuleExports::NAME, NoImportModuleExports::PLUGIN, pass, fail)
        .change_rule_path("importer.ts")
        .with_import_plugin(true)
        .test_and_snapshot();

    let code = "import foo from 'path'\nmodule.exports = foo";
    for entry in
        ["index.js", "package-named/index.js", "unbuilt-package/index.js", "bom-package/index.js"]
    {
        Tester::new::<&str>(
            NoImportModuleExports::NAME,
            NoImportModuleExports::PLUGIN,
            vec![code],
            vec![],
        )
        .change_rule_path(entry)
        .with_import_plugin(true)
        .intentionally_allow_no_fix_tests()
        .test();
    }
}

#[test]
fn rejects_unknown_option() {
    let config = serde_json::json!([{ "exception": ["**/a.js"] }]);
    assert!(NoImportModuleExports::from_configuration(config).is_err());
}
