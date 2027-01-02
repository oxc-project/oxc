use oxc_span::SourceType;
use oxc_transformer::{JsxOptions, JsxRuntime, ReactRefreshOptions, TransformOptions};

use crate::test_with_source_type;

fn refresh_options() -> TransformOptions {
    TransformOptions {
        jsx: JsxOptions {
            jsx_plugin: true,
            development: true,
            runtime: JsxRuntime::Automatic,
            refresh: Some(ReactRefreshOptions::default()),
            ..JsxOptions::default()
        },
        ..TransformOptions::default()
    }
}

#[test]
fn refresh_reset_comment() {
    let source_text = r#"// @refresh reset
import { useState } from "react";

export default function App() {
    const [count, setCount] = useState(0);
    return <button onClick={() => setCount(count + 1)}>{count}</button>;
}
"#;
    let result = test_with_source_type(source_text, SourceType::jsx(), &refresh_options()).unwrap();
    assert!(
        result.contains(", true);"),
        "a @refresh reset comment should pass forceReset=true: {result}"
    );
}

#[test]
fn no_refresh_reset_without_comment() {
    let source_text = r#"import { useState } from "react";

export default function App() {
    const [count, setCount] = useState(0);
    return <button onClick={() => setCount(count + 1)}>{count}</button>;
}
"#;
    let result = test_with_source_type(source_text, SourceType::jsx(), &refresh_options()).unwrap();
    assert!(
        !result.contains(", true);"),
        "forceReset should not be emitted without the comment: {result}"
    );
}
