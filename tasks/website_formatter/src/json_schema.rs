use std::{fs, path::Path};

use oxfmt::oxfmtrc::Oxfmtrc;
use schemars::schema_for;
use website_common::{Renderer, generate_schema_json};

pub fn write_schema_json(path: &Path) {
    let mut json = generate_schema_json::<Oxfmtrc>();
    json.push('\n');
    fs::write(path, json).expect("failed to write schema JSON");
}

#[test]
#[expect(clippy::disallowed_methods)]
fn test_schema_json() {
    use project_root::get_project_root;

    let path = get_project_root().unwrap().join("npm/oxfmt/configuration_schema.json");
    let json = generate_schema_json::<Oxfmtrc>();
    let existing_json = fs::read_to_string(&path).unwrap_or_default();
    assert_eq!(
        existing_json.trim().replace("\r\n", "\n"),
        json.trim().replace("\r\n", "\n"),
        "The generated schema JSON does not match the existing one. Run `just formatter-schema-json` to update it.",
    );
}

#[test]
fn test_schema_markdown() {
    let snapshot = generate_schema_markdown();
    insta::with_settings!({ prepend_module_to_snapshot => false }, {
        insta::assert_snapshot!(snapshot);
    });
}

#[expect(clippy::print_stdout)]
pub fn print_schema_markdown() {
    println!("{}", generate_schema_markdown());
}

fn generate_schema_markdown() -> String {
    let root_schema = schema_for!(Oxfmtrc);
    let mut renderer = Renderer::new(root_schema);
    // `overrides[n].options` accepts the same options as the top-level,
    // so skip expanding them to avoid duplicating every option (and exceeding h6).
    renderer.with_property_filters(vec!["overrides[n].options"]);
    renderer.render()
}
