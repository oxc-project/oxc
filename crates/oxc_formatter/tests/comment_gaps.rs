//! A comment in every gap between the tokens of every template:
//! the output loses no comment and no code, binds an annotation and a cast to the same node, and is a fixpoint.
//!
//! Not checked here: what a suppression or a directive is for, and the order of several comments, which the fixtures compare.
//!
//! A fixture covers the places someone thought of, this the others. For a new syntax, add a line to the templates.
//! The snapshot holds the violations known today: a new one is to fix, not to accept.

use std::panic::catch_unwind;

use cow_utils::CowUtils;

use oxc_allocator::Allocator;
use oxc_formatter::{JsFormatOptions, detect_code_removal, parse_for_format};
use oxc_formatter_core::LineWidth;
use oxc_parser::Source;
use oxc_span::SourceType;

/// What goes in a gap. No two at once: most pairs that differ are places nobody writes.
const COMMENTS: &[&str] = &[
    "/* c */ ",
    "/* c */\n",
    "\n/* c */\n",
    "// c\n",
    "\n// c\n",
    "/* @__PURE__ */ ",
    "/** @type {T} */ ",
    "\n// prettier-ignore\n",
];

/// Where a comment can go, in the templates.
const GAP: char = '·';

#[rustfmt::skip]
const JSX: &[&str] = &[
    r#"import· a·,· {· b·,· c· as· d· }· from· "e"·;"#,
    r#"export· {· a· as· b· }· from· "c"·;"#,
    "export· default· a·;",
    r#"export· *· as· a· from· "b"·;"#,
    "const· a· =· b·,· c· =· d·;",
    "let· {· a·,· b·:· c· =· d· }· =· e·;",
    "x =· a· ?· b· :· c·;",
    "x =· a· ||· b· &&· c·;",
    "x =· a· +· b·;",
    "x =· !·a·;",
    "x =· typeof· a·;",
    "x =· a·.·b·(· c·,· d· )·;",
    "x =· a·?.·b·[· c· ]·;",
    "x =· new· A·(· b· )·;",
    "x =· {· a·:· b·,· c·,· [· d· ]·:· e·,· ...·f· }·;",
    "x =· [· a·,· b· ]·;",
    "x =· (· a· ||· b· )·.·c·;",
    "x =· (· a·,· b· )·;",
    "x =· async· (· a·,· b· =· 1· )· =>· c·;",
    "x =· a· =>· {· b· }·;",
    "x =· function· a·(· b· )· {· }·;",
    "x =· `${· a· }`·;",
    "x =· a·`b`·;",
    "++·a·; a·++·;",
    "function· a·(· b·,· ...·c· )· {· return· d· }·",
    "function·*· a·(· )· {· yield· b· }·",
    "async· function· a·(· )· {· await· b· }·",
    "class· A· extends· B· {· static· a· =· b·;· get· c·(· )· {· }· #·d· }·",
    "if· (· a· )· b·;· else· c·;",
    "if· (· a· )· {· }· else· {· }·",
    "for· (· let· a· =· 0· ;· a· ;· a·++· )· b·;",
    "for· (· const· a· of· b· )· c·;",
    "for· (· const· a· in· b· )· {· }·",
    "while· (· a· )· b·;",
    "do· a·;· while· (· b· )·;",
    "switch· (· a· )· {· case· b·:· c·;· default·:· d· }·",
    "try· {· }· catch· (· a· )· {· }· finally· {· }·",
    "throw· a·;",
    "a·:· b·;",
    "break· a·;",
    r#"x =· <a· b· =· "c"· {· ...·d· }· >{· e· }</a>·;"#,
    r#"import· *· as· a· from· "b"· with· {· type·:· "json"· }·;"#,
    r#"import· a· from· "b"·;"#,
    r#"x =· import·(· "a"·,· b· )·;"#,
    "x =· import·.·meta·;",
    "x =· function· (· )· {· return· new·.·target· }·;",
    "x =· {· get· a·(· )· {· }·,· async· *· [· b· ]·(· c· )· {· }· }·;",
    "x =· a·?.·(· b· )·;",
    "x =· a·?.·[· b· ]·;",
    "a·,· b·;",
    "a· +=· b·;",
    "(· {· a· =· b·,· [· c· ]·:· d·,· ...·e· }· =· f· )·;",
    "[· a·,· ,· b· =· c·,· ...·d· ]· =· e·;",
    "delete· a·.·b·; void· a·;",
    "class· A· {· static· {· a· }· *· b·(· )· {· }· static· async· c·(· )· {· }· accessor· d· =· e·; }",
    "@·a· @·b·(· c· )· class· A· {· @·d· e·; }",
    "x =· class· extends· (· a·,· b· )· {· }·;",
    "for· (· ;· ;· )· {· }·",
    "function· a·(· )· {· return· b· ||· c·;· throw· d·,· e· }·",
    r#"function· a·(· )· {· "use strict"·;· b· }·"#,
    "x =· <a·.·b· c·:·d· e·={· f· }· />·;",
    "x =· <>·{· a· }·{· ...·b· }</>·;",
    "x =· a· ?· b· :· c· ?· d· :· e·;",
    "x =· (· a· )· =>· (· b· )· =>· (· {· }· )·;",
];

#[rustfmt::skip]
const TS: &[&str] = &[
    "type· A· <· B· extends· C· =· D· >· =· E·;",
    "type A =· |· B· |· C·;",
    "type A =· B· &· C·;",
    "type A =· B· extends· C· ?· D· :· E·;",
    "type A =· {· [· K· in· B· as· C· ]·?·:· D· }·;",
    "type A =· (· a·:· B· )· =>· C·;",
    r#"type A =· B·[· "c"· ]·;"#,
    "type A =· B·<· C·,· D· >·;",
    "type A =· keyof· B·;",
    "type A =· [· a·:· B·,· ...·C· ]·;",
    "interface· A· extends· B·,· C· {· a·?·:· B·;· c·(· )·:· D· }·",
    "let· a·:· B· =· c· as· D·;",
    "x =· a· satisfies· B·;",
    "x =· a·!·.·b·;",
    "function· a·(· this·:· A·,· b·?·:· B· )·:· b· is· C· {· }·",
    "abstract· class· A· {· private· readonly· a·:· B·;· constructor·(· private· b·:· C· )· {· }· }·",
    "enum· A· {· B· =· 1·,· C· }·",
    r#"declare· module· "a"· {· }·"#,
    "namespace· A·.·B· {· }·",
    r#"import· type· {· A· }· from· "b"·;"#,
    r#"import· a· =· require·(· "b"· )·;"#,
    "export· =· a·;",
    "type A =· typeof· b·.·c·<· D· >·;",
    r#"type A =· import·(· "b"· )·.·C·;"#,
    "type A =· B· extends· infer· C· extends· D· ?· C· :· never·;",
    "type A =· `${· B· }`·;",
    "type A =· new· (· a·?·:· B· )· =>· C·;",
    "type A =· (· B· |· C· )·[· ]·;",
    "type A =· readonly· B·[· ]·;",
    "type A =· {· readonly· a·:· B·,· [· k·:· C· ]·:· D·;· new·(· )·:· E·;· get· f·(· )·:· G· }·;",
    "x =· a·<· B· >·(· c· )·;",
    "x =· new· a·<· B· >·(· c· )·;",
    "x =· <· A·,· >(· a·:· A· )·:· B· =>· c·;",
    "let· a·!·:· B·;",
    "function· a·(· b·:· C· )·:· asserts· b· is· D·;",
    "class· A·<· B· >· extends· C·<· D· >· implements· E·,· F· {· declare· a·?·:· B·;· static· readonly· b· =· c·; override· d·(· )·:· E·; }",
    "class· A· {· [· k·:· B· ]·:· C·;· get· d·(· )·:· E· {· }· }",
    "import· a· =· b·.·c·;",
    "export· as· namespace· a·;",
    "declare· global· {· }·",
    r#"export· type· *· as· a· from· "b"·;"#,
    r#"const· enum· A· {· "b"· =· 1· }·"#,
];

fn format(source: &str, source_type: SourceType) -> String {
    let allocator = Allocator::default();
    let options =
        JsFormatOptions { line_width: LineWidth::try_from(80).unwrap(), ..Default::default() };
    let formatted =
        oxc_formatter::format(Source::from_str(source, source_type, &allocator), options);
    formatted.result.unwrap().print().unwrap().into_code()
}

fn parses(source: &str, source_type: SourceType) -> bool {
    let allocator = Allocator::default();
    parse_for_format(Source::from_str(source, source_type, &allocator)).diagnostics.is_empty()
}

/// What is wrong with the output of `source`, `None` when nothing is.
fn violation(source: &str, source_type: SourceType) -> Option<String> {
    let output = format(source, source_type);
    if let Some(diff) = detect_code_removal(source, &output, source_type) {
        return Some(format!("--- output\n{output}--- changes\n{diff}\n"));
    }
    let second = format(&output, source_type);
    (second != output).then(|| format!("--- output\n{output}--- second pass\n{second}"))
}

#[test]
fn comment_gaps() {
    let mut inputs = 0;
    let mut violations = Vec::new();
    for (templates, source_type) in [(JSX, SourceType::jsx()), (TS, SourceType::ts())] {
        for template in templates {
            assert!(parses(&template.cow_replace(GAP, ""), source_type), "no syntax: {template}");
            for (gap, _) in template.match_indices(GAP) {
                for comment in COMMENTS {
                    let source = format!("{} {comment}{}\n", &template[..gap], &template[gap..])
                        .cow_replace(GAP, "")
                        .into_owned();
                    // A line break is not allowed everywhere, nor is a comment in a JSX text one
                    if !parses(&source, source_type) {
                        continue;
                    }
                    inputs += 1;
                    let violation = catch_unwind(|| violation(&source, source_type))
                        .unwrap_or_else(|_| Some("--- panics\n".to_string()));
                    if let Some(violation) = violation {
                        violations.push(format!("\n=== input\n{source}{violation}"));
                    }
                }
            }
        }
    }

    let report =
        format!("{inputs} inputs, {} violations\n{}", violations.len(), violations.concat());
    insta::with_settings!({
        snapshot_path => ".",
        prepend_module_to_snapshot => false,
        omit_expression => true,
    }, {
        insta::assert_snapshot!("comment_gaps", report);
    });
}
