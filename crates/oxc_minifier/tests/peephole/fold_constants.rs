static MAX_SAFE_FLOAT: f64 = 9_007_199_254_740_991_f64;
static NEG_MAX_SAFE_FLOAT: f64 = -9_007_199_254_740_991_f64;

static MAX_SAFE_INT: i64 = 9_007_199_254_740_991_i64;
static NEG_MAX_SAFE_INT: i64 = -9_007_199_254_740_991_i64;

use oxc_allocator::Allocator;
use oxc_codegen::{Codegen, CodegenOptions};
use oxc_parser::Parser;
use oxc_span::SourceType;

use crate::{Compressor, default_options, test, test_same, test_smallest};

fn fold(source_text: &str, expected: &str) {
    let source_text = format!("NOOP({source_text})");
    let expected = format!("NOOP({expected})");
    test(&source_text, &expected);
}

fn fold_same(source_text: &str) {
    fold(source_text, source_text);
}

#[test]
fn test_comparison() {
    fold("(1, 2) !== 2", "!1");
    fold_same("({} <= {})");
    fold_same("({} >= {})");
    fold_same("({} > {})");
    fold_same("({} < {})");
    fold_same("([] <= [])");
    fold_same("([] >= [])");
    fold_same("([] > [])");
    fold_same("([] < [])");
}

#[test]
fn undefined_comparison1() {
    fold("undefined == undefined", "!0");
    fold("undefined == null", "!0");
    fold("undefined == void 0", "!0");

    fold("undefined == 0", "!1");
    fold("undefined == 1", "!1");
    fold("undefined == 'hi'", "!1");
    fold("undefined == true", "!1");
    fold("undefined == false", "!1");

    fold("undefined === undefined", "!0");
    fold("undefined === null", "!1");
    fold("undefined === void 0", "!0");

    fold("undefined == this", "this == null");
    fold("undefined == x", "x == null");

    fold("undefined != undefined", "!1");
    fold("undefined != null", "!1");
    fold("undefined != void 0", "!1");

    fold("undefined != 0", "!0");
    fold("undefined != 1", "!0");
    fold("undefined != 'hi'", "!0");
    fold("undefined != true", "!0");
    fold("undefined != false", "!0");

    fold("undefined !== undefined", "!1");
    fold("undefined !== void 0", "!1");
    fold("undefined !== null", "!0");

    fold("undefined != this", "this != null");
    fold("undefined != x", "x != null");

    fold("undefined < undefined", "!1");
    fold("undefined > undefined", "!1");
    fold("undefined >= undefined", "!1");
    fold("undefined <= undefined", "!1");

    fold("0 < undefined", "!1");
    fold("true > undefined", "!1");
    fold("'hi' >= undefined", "!1");
    fold("null <= undefined", "!1");

    fold("undefined < 0", "!1");
    fold("undefined > true", "!1");
    fold("undefined >= 'hi'", "!1");
    fold("undefined <= null", "!1");

    fold("null == undefined", "!0");
    fold("0 == undefined", "!1");
    fold("1 == undefined", "!1");
    fold("'hi' == undefined", "!1");
    fold("true == undefined", "!1");
    fold("false == undefined", "!1");
    fold("null === undefined", "!1");
    fold("void 0 === undefined", "!0");

    fold("undefined == NaN", "!1");
    fold("NaN == undefined", "!1");
    fold("undefined == Infinity", "!1");
    fold("Infinity == undefined", "!1");
    fold("undefined == -Infinity", "!1");
    fold("-Infinity == undefined", "!1");
    fold("({}) == undefined", "!1");
    fold("undefined == ({})", "!1");
    fold("([]) == undefined", "!1");
    fold("undefined == ([])", "!1");
    fold("(/a/g) == undefined", "!1");
    fold("undefined == (/a/g)", "!1");
    fold("(function(){}) == undefined", "!1");
    fold("undefined == (function(){})", "!1");

    fold("undefined != NaN", "!0");
    fold("NaN != undefined", "!0");
    fold("undefined != Infinity", "!0");
    fold("Infinity != undefined", "!0");
    fold("undefined != -Infinity", "!0");
    fold("-Infinity != undefined", "!0");
    fold("({}) != undefined", "!0");
    fold("undefined != ({})", "!0");
    fold("([]) != undefined", "!0");
    fold("undefined != ([])", "!0");
    fold("(/a/g) != undefined", "!0");
    fold("undefined != (/a/g)", "!0");
    fold("(function(){}) != undefined", "!0");
    fold("undefined != (function(){})", "!0");

    fold("this == undefined", "this == null");
    fold("x == undefined", "x == null");
}

#[test]
fn test_undefined_comparison2() {
    fold("\"123\" !== void 0", "!0");
    fold("\"123\" === void 0", "!1");

    fold("void 0 !== \"123\"", "!0");
    fold("void 0 === \"123\"", "!1");
}

#[test]
fn test_undefined_comparison3() {
    fold("\"123\" !== undefined", "!0");
    fold("\"123\" === undefined", "!1");

    fold("undefined !== \"123\"", "!0");
    fold("undefined === \"123\"", "!1");
}

#[test]
fn test_null_comparison1() {
    fold("null == undefined", "!0");
    fold("null == null", "!0");
    fold("null == void 0", "!0");

    fold("null == 0", "!1");
    fold("null == 1", "!1");
    fold("null == 0n", "!1");
    fold("null == 1n", "!1");
    fold("null == 'hi'", "!1");
    fold("null == true", "!1");
    fold("null == false", "!1");

    fold("null === undefined", "!1");
    fold("null === null", "!0");
    fold("null === void 0", "!1");
    fold_same("x===null");

    fold_same("this==null");
    fold_same("x==null");

    fold("null != undefined", "!1");
    fold("null != null", "!1");
    fold("null != void 0", "!1");

    fold("null != 0", "!0");
    fold("null != 1", "!0");
    fold("null != 0n", "!0");
    fold("null != 1n", "!0");
    fold("null != 'hi'", "!0");
    fold("null != true", "!0");
    fold("null != false", "!0");

    fold("null !== undefined", "!0");
    fold("null !== void 0", "!0");
    fold("null !== null", "!1");

    fold_same("this!=null");
    fold_same("x!=null");

    fold("null < null", "!1");
    fold("null > null", "!1");
    fold("null >= null", "!0");
    fold("null <= null", "!0");

    fold("0 < null", "!1");
    fold("0 > null", "!1");
    fold("0 >= null", "!0");
    fold("0n < null", "!1");
    fold("0n > null", "!1");
    fold("0n >= null", "!0");
    fold("true > null", "!0");
    fold("'hi' < null", "!1");
    fold("'hi' >= null", "!1");
    fold("null <= null", "!0");

    fold("null < 0", "!1");
    fold("null < 0n", "!1");
    fold("null > true", "!1");
    fold("null < 'hi'", "!1");
    fold("null >= 'hi'", "!1");
    fold("null <= null", "!0");

    fold("null == null", "!0");
    fold("0 == null", "!1");
    fold("1 == null", "!1");
    fold("'hi' == null", "!1");
    fold("true == null", "!1");
    fold("false == null", "!1");
    fold("null === null", "!0");
    fold("void 0 === null", "!1");

    fold("null == NaN", "!1");
    fold("NaN == null", "!1");
    fold("null == Infinity", "!1");
    fold("Infinity == null", "!1");
    fold("null == -Infinity", "!1");
    fold("-Infinity == null", "!1");
    fold("({}) == null", "!1");
    fold("null == ({})", "!1");
    fold("([]) == null", "!1");
    fold("null == ([])", "!1");
    fold("(/a/g) == null", "!1");
    fold("null == (/a/g)", "!1");
    fold("(function(){}) == null", "!1");
    fold("null == (function(){})", "!1");

    fold("null != NaN", "!0");
    fold("NaN != null", "!0");
    fold("null != Infinity", "!0");
    fold("Infinity != null", "!0");
    fold("null != -Infinity", "!0");
    fold("-Infinity != null", "!0");
    fold("({}) != null", "!0");
    fold("null != ({})", "!0");
    fold("([]) != null", "!0");
    fold("null != ([])", "!0");
    fold("(/a/g) != null", "!0");
    fold("null != (/a/g)", "!0");
    fold("(function(){}) != null", "!0");
    fold("null != (function(){})", "!0");

    fold_same("({a:f()})==null");
    fold_same("[f()]==null");

    fold_same("this==null");
    fold_same("x==null");
}

#[test]
fn test_boolean_boolean_comparison() {
    fold_same("!x == !y");
    fold_same("!x < !y");
    fold("!x!==!y", "!x != !y");

    fold_same("!x == !x"); // foldable
    fold_same("!x <! x"); // foldable
    fold("!x !== !x", "!x != !x"); // foldable
}

#[test]
fn test_boolean_number_comparison() {
    fold_same("!x==+y");
    fold_same("!x<=+y");
    fold_same("!x !== +y");
}

#[test]
fn test_number_boolean_comparison() {
    fold_same("+x==!y");
    fold_same("+x<=!y");
    fold_same("+x === !y");
}

#[test]
fn test_boolean_string_comparison() {
    fold_same("!x==''+y");
    fold_same("!x<=''+y");
    fold_same("!x !== '' + y");
}

#[test]
fn test_string_boolean_comparison() {
    fold_same("''+x==!y");
    fold_same("''+x<=!y");
    fold_same("'' + x === !y");
}

#[test]
fn test_number_number_comparison() {
    fold("1 > 1", "!1");
    fold("2 == 3", "!1");
    fold("3.6 === 3.6", "!0");
    fold_same("+x > +y");
    fold_same("+x == +y");
    fold("+x === +y", "+x == +y");
    fold_same("+x > +x"); // foldable to false
    fold_same("+x == +x");
    fold("+x === +x", "+x == +x");
}

#[test]
fn test_string_string_comparison() {
    fold("'a' < 'b'", "!0");
    fold("'a' <= 'b'", "!0");
    fold("'a' > 'b'", "!1");
    fold("'a' >= 'b'", "!1");
    fold("+'a' < +'b'", "!1");
    fold_same("typeof a < 'a'");
    fold_same("'a' >= typeof a");
    fold_same("typeof a < typeof a");
    fold_same("typeof a >= typeof a");
    fold("typeof 3 > typeof 4", "!1");
    fold("typeof function() {} < typeof function() {}", "!1");
    fold("'a' == 'a'", "!0");
    fold("'b' != 'a'", "!0");
    fold_same("typeof a != 'number'");
    fold_same("typeof a != 'unknown'"); // IE
    fold("'a' === 'a'", "!0");
    fold("'b' !== 'a'", "!0");
    fold_same("'' + x <= '' + y");
    fold_same("'' + x != '' + y");
    fold("'' + x === '' + y", "'' + x == '' + y");

    fold_same("'' + x <= '' + x"); // potentially foldable
    fold_same("'' + x != '' + x"); // potentially foldable
    fold("'' + x === '' + x", "'' + x == '' + x"); // potentially foldable

    test(r#"if ("string" !== "\u000Bstr\u000Bing\u000B") {}"#, "");
}

#[test]
fn test_number_string_comparison() {
    fold("1 < '2'", "!0");
    fold("2 > '1'", "!0");
    fold("123 > '34'", "!0");
    fold("NaN >= 'NaN'", "!1");
    fold("1 == '2'", "!1");
    fold("1 != '1'", "!1");
    fold("NaN == 'NaN'", "!1");
    fold("1 === '1'", "!1");
    fold("1 !== '1'", "!0");
    fold_same("+x>''+y");
    fold_same("+x==''+y");
    fold_same("+x !== '' + y");
}

#[test]
fn test_string_number_comparison() {
    fold("'1' < 2", "!0");
    fold("'2' > 1", "!0");
    fold("'123' > 34", "!0");
    fold("'NaN' < NaN", "!1");
    fold("'1' == 2", "!1");
    fold("'1' != 1", "!1");
    fold("'NaN' == NaN", "!1");
    fold("'1' === 1", "!1");
    fold("'1' !== 1", "!0");
    fold_same("''+x<+y");
    fold_same("''+x==+y");
    fold_same("'' + x === +y");
}

#[test]
fn test_nan_comparison() {
    fold("NaN < 1", "!1");
    fold("NaN <= 1", "!1");
    fold("NaN > 1", "!1");
    fold("NaN >= 1", "!1");
    fold("NaN < 1n", "!1");
    fold("NaN <= 1n", "!1");
    fold("NaN > 1n", "!1");
    fold("NaN >= 1n", "!1");

    fold("NaN < NaN", "!1");
    fold("NaN >= NaN", "!1");
    fold("NaN == NaN", "!1");
    fold("NaN === NaN", "!1");

    fold("NaN < null", "!1");
    fold("null >= NaN", "!1");
    fold("NaN == null", "!1");
    fold("null != NaN", "!0");
    fold("null === NaN", "!1");

    fold("NaN < undefined", "!1");
    fold("undefined >= NaN", "!1");
    fold("NaN == undefined", "!1");
    fold("undefined != NaN", "!0");
    fold("undefined === NaN", "!1");

    fold_same("NaN<x");
    fold_same("x>=NaN");
    fold("NaN==x", "x==NaN");
    fold_same("x!=NaN");
    fold("NaN === x", "x === NaN");
    fold_same("x !== NaN");
    fold("NaN==foo()", "foo()==NaN");
}

#[test]
fn test_shadowed_nan_comparison() {
    test_same("function f(x, NaN) { return NaN === x; }");
    test_same("function f(x, NaN) { return x !== NaN; }");
}

#[test]
fn test_object_comparison1() {
    fold("!new Date()", "!1");
    fold("!!new Date()", "!0");
    fold_same("!new Date(foo)");

    fold("new Date() == null", "!1");
    fold("new Date() == undefined", "!1");
    fold("new Date() != null", "!0");
    fold("new Date() != undefined", "!0");
    fold("null == new Date()", "!1");
    fold("undefined == new Date()", "!1");
    fold("null != new Date()", "!0");
    fold("undefined != new Date()", "!0");
    fold("new Date(foo) != undefined", "new Date(foo) != null");
}

#[test]
fn js_typeof() {
    fold("x = typeof 1n", "x = \"bigint\"");
    fold("x = typeof 1", "x = \"number\"");
    fold("x = typeof 'foo'", "x = \"string\"");
    fold("x = typeof true", "x = \"boolean\"");
    fold("x = typeof false", "x = \"boolean\"");
    fold("x = typeof null", "x = \"object\"");
    fold("x = typeof undefined", "x = \"undefined\"");
    fold("x = typeof void 0", "x = \"undefined\"");
    fold("x = typeof []", "x = \"object\"");
    fold("x = typeof [1]", "x = \"object\"");
    fold("x = typeof [1,[]]", "x = \"object\"");
    fold("x = typeof {}", "x = \"object\"");
    test("var a, b; NOOP(x = typeof (a === b))", "var a, b; NOOP(x = \"boolean\")");
    test("var foo; NOOP(x = typeof { foo })", "var foo; NOOP(x = \"object\")");
    fold("x = typeof function() {}", "x = 'function'");
    fold("x = typeof (() => {})", "x = 'function'");
    fold("x = typeof class{}", "x = \"function\"");
    fold_same("x = typeof foo"); // no sideeffect, but we don't know the result

    fold_same("x = typeof[1,[foo()]]");
    fold_same("x = typeof{bathwater:baby()}");
    fold_same("x = typeof class { static { foo() } }");

    fold("typeof NaN", "'number'");
    fold("typeof Infinity", "'number'");
    fold("typeof Math.E", "'number'");
    fold("typeof Math.LN10", "'number'");
    fold("typeof Math.LN2", "'number'");
    fold("typeof Math.LOG10E", "'number'");
    fold("typeof Math.LOG2E", "'number'");
    fold("typeof Math.PI", "'number'");
    fold("typeof Math.SQRT1_2", "'number'");
    fold("typeof Math.SQRT2", "'number'");
    fold_same("typeof Math.missing");

    fold("typeof Number.POSITIVE_INFINITY", "'number'");
    fold("typeof Number.NEGATIVE_INFINITY", "'number'");
    fold("typeof Number.EPSILON", "'number'");
    fold("typeof Number.NaN", "'number'");
    fold("typeof Number.MAX_VALUE", "'number'");
    fold("typeof Number.MIN_VALUE", "'number'");
    fold("typeof Number.MAX_SAFE_INTEGER", "'number'");
    fold("typeof Number.MIN_SAFE_INTEGER", "'number'");
    fold_same("typeof Number.UNKNOWN");
}

#[test]
fn test_fold_unary() {
    fold_same("!foo()");
    fold_same("~foo()");
    fold_same("-foo()");

    fold("a=!true", "a=!1");
    fold("a=!10", "a=!1");
    fold("a=!false", "a=!0");
    fold_same("a=!foo()");
    fold_same("a = !!void b");

    fold("a=-0", "a=-0");
    fold("a=-(0)", "a=-0");
    fold("a=-Infinity", "a=-1e400");
    fold("a=-NaN", "a=NaN");
    fold_same("a=-foo()");
    fold("-undefined", "NaN");
    fold("-null", "-0");
    fold("-NaN", "NaN");

    fold("a=+true", "a=1");
    fold("a=+10", "a=10");
    fold("a=+false", "a=0");
    fold_same("a=+foo()");
    fold_same("a=+f");
    fold("a=+(f?true:false)", "a=+!!f");
    fold("a=+(f?!0:!1)", "a=+!!f");
    fold_same("a=+(f?(foo, !0):(bar, !1))");
    fold("a=+0", "a=0");
    fold("a=+Infinity", "a=1e400");
    fold("a=+NaN", "a=NaN");
    fold("a=+-7", "a=-7");
    fold("a=+.5", "a=.5");

    fold("a=~~0", "a=0");
    fold("a=~~10", "a=10");
    fold("a=~-7", "a=6");
    fold_same("a=~~foo()");
    fold("a=~0xffffffff", "a=0");
    fold("a=~~0xffffffff", "a=-1");
    fold("a=~.5", "a=-1");

    fold("a=+[]", "a=0");
    fold_same("a=+[...foo]");
    fold("a=+[,]", "a=0");
    fold("a=+[0]", "a=0");
    fold("a=+['0x10']", "a=16");
    fold("a=+[[]]", "a=0");
    fold("a=+[0, 1]", "a=NaN");
    test_same("var foo; NOOP(a=+[0, ...foo])"); // can be either `a=0` or `a=NaN` (also `...foo` may have a side effect)
    test("var foo; NOOP(a=+[0, ...[foo ? 'foo': ''], 1])", "var foo; NOOP(a=NaN)");

    fold("a=+[false]", "a=NaN"); // `+"false"`
    fold("a=+[true]", "a=NaN"); // `+"true"`
    fold("a=+[undefined]", "a=0"); // `+""`
    fold("a=+[null]", "a=0"); // `+""`
}

#[test]
fn test_fold_unary_big_int() {
    fold("-(1n)", "-1n");
    fold("- -1n", "1n");
    fold("!1n", "!1");
    fold("~0n", "-1n");

    fold("~-1n", "0n");
    fold("~~1n", "1n");

    fold("~0x3n", "-4n");
    fold("~0b11n", "-4n");
}

#[test]
fn test_unary_ops_string_compare() {
    fold_same("a = -1");
    fold("a = ~0", "a = -1");
    fold("a = ~1", "a = -2");
    fold("a = ~101", "a = -102");

    fold("a = ~1.1", "a = -2");
    fold("a = ~0x3", "a = -4"); // Hexadecimal number
    fold("a = ~9", "a = -10"); // Despite `-10` is longer than `~9`, the compiler still folds it.
    fold_same("a = ~b");
    fold("a = ~NaN", "a = -1");
    fold("a = ~-Infinity", "a = -1");
    fold("x = ~2147483658.0", "x = 2147483637");
    fold("x = ~-2147483658", "x = -2147483639");
}

#[test]
fn test_fold_logical_op() {
    fold("x = true && x", "x = x");
    fold("x = [foo()] && x", "x = (foo(),x)");

    fold("x = false && x", "x = !1");
    fold("x = true || x", "x = !0");
    fold("x = false || x", "x = x");
    fold("x = 0 && x", "x = 0");
    fold("x = 3 || x", "x = 3");
    fold("x = 0n && x", "x = 0n");
    fold("x = 3n || x", "x = 3n");
    fold("x = false || 0", "x = 0");

    // unfoldable, because the right-side may be the result
    fold("a = x && true", "a=x && !0");
    fold("a = x && false", "a=x && !1");
    fold("a = x || 3", "a=x || 3");
    fold("a = x || false", "a=x || !1");
    fold("a = b ? c : x || false", "a=b ? c : x || !1");
    fold("a = b ? x || false : c", "a=b ? x || !1 : c");
    fold("a = b ? c : x && true", "a=b ? c : x && !0");
    fold("a = b ? x && true : c", "a=b ? x && !0 : c");

    fold("a = x || false ? b : c", "a = x ? b : c");
    fold("a = x && true ? b : c", "a = x ? b : c");

    fold("x = foo() || true || bar()", "x = foo() || !0");
    fold("x = foo() || true && bar()", "x = foo() || bar()");
    fold("x = foo() || false && bar()", "x = foo() || !1");
    fold("x = foo() && false && bar()", "x = foo() && !1");
    fold("x = foo() && false || bar()", "x = (foo(), bar())");
    fold("x = foo() || false || bar()", "x = foo() || bar()");
    fold("x = foo() && true && bar()", "x = foo() && bar()");
    fold("x = foo() || true || bar()", "x = foo() || !0");
    fold("x = foo() && false && bar()", "x = foo() && !1");
    fold("x = foo() && 0 && bar()", "x = foo() && 0");
    fold("x = foo() && 1 && bar()", "x = foo() && bar()");
    fold("x = foo() || 0 || bar()", "x = foo() || bar()");
    fold("x = foo() || 1 || bar()", "x = foo() || 1");
    fold("x = foo() && 0n && bar()", "x = foo() && 0n");
    fold("x = foo() && 1n && bar()", "x = foo() && bar()");
    fold("x = foo() || 0n || bar()", "x = foo() || bar()");
    fold("x = foo() || 1n || bar()", "x = foo() || 1n");
    fold_same("x = foo() || bar() || baz()");
    fold_same("x = foo() && bar() && baz()");

    fold("0 || b()", "b()");
    fold("1 && b()", "b()");
    fold("a() && (1 && b())", "a() && b()");
    fold("(a() && 1) && b()", "a() && b()");

    fold("(x || '') || y", "x || y");
    fold("false || (x || '')", "x || ''");
    fold("(x && 1) && y", "x && y");
    fold("true && (x && 1)", "x && 1");

    // Really not foldable, because it would change the type of the
    // expression if foo() returns something truthy but not true.
    // Cf. FoldConstants.tryFoldAndOr().
    // An example would be if foo() is 1 (truthy) and bar() is 0 (falsey):
    // (1 && true) || 0 == true
    // 1 || 0 == 1, but true =/= 1
    fold("x = foo() && true || bar()", "x = foo() && !0 || bar()");
    fold("foo() && true || bar()", "foo() && !0 || bar()");

    test("var y; x = (true && y)()", "var y; x = y()");
    test("var y; x = (true && y.z)()", "var y; x = (0, y.z)()");
    test("var y; x = (false || y)()", "var y; x = y()");
    test("var y; x = (false || y.z)()", "var y; x = (0, y.z)()");
}

#[test]
fn test_fold_logical_op2() {
    fold("x = function(){} && x", "x=x");
    fold("x = true && function(){}", "x=function(){}");
    fold("x = [(function(){alert(x)})()] && x", "x=((function(){alert(x)})(),x)");
}

// `cjs-module-lexer` scans `module.exports = { ... }` syntactically. esbuild
// emits `0 && (module.exports = { ... })` as a parse-time hint when the real
// exports happen through helpers the lexer can't trace; folding the hint
// away breaks `import { X } from "<cjs-pkg>"` consumers.
//
// Hint emission site (esbuild v0.28.0):
// https://github.com/evanw/esbuild/blob/v0.28.0/internal/linker/linker.go#L5127-L5138
//
// See also #4878 — the original guard, removed by the #8618 refactor.
#[test]
fn test_preserve_cjs_module_lexer_hint() {
    test_same("0 && (module.exports = { version });");
    test_same("0 && (module.exports = { a, b, c });");
    // Compound assignments aren't real lexer hints — keep folding them.
    fold("x = 0 && (module.exports ||= y)", "x = 0");
    // Non-export-shape RHS still folds.
    fold("x = 0 && foo()", "x = 0");
}

#[test]
fn test_fold_nullish_coalesce() {
    // fold if left is null/undefined
    fold("null ?? 1", "1");
    fold("undefined ?? false", "!1");
    fold("(a(), null) ?? 1", "(a(), 1)");

    fold("x = [foo()] ?? x", "x = [foo()]");

    // short circuit on all non nullish LHS
    fold("x = false ?? x", "x = !1");
    fold("x = true ?? x", "x = !0");
    fold("x = 0 ?? x", "x = 0");
    fold("x = 3 ?? x", "x = 3");

    // unfoldable, because the right-side may be the result
    fold("a = x ?? true", "a = x ?? !0");
    fold("a = x ?? false", "a = x ?? !1");
    fold_same("a = x ?? 3");
    fold("a = b ? c : x ?? false", "a = b ? c : x ?? !1");
    fold("a = b ? x ?? false : c", "a = b ? x ?? !1 : c");

    // folded, but not here.
    fold("a = x ?? false ? b : c", "a = x ?? !1 ? b : c");
    fold("a = x ?? true ? b : c", "a = x ?? !0 ? b : c");

    fold("x = foo() ?? true ?? bar()", "x = foo() ?? !0 ?? bar()");
    fold("x = foo() ?? (true && bar())", "x = foo() ?? bar()");
    fold("x = (foo() || false) ?? bar()", "x = (foo() || !1) ?? bar()");

    fold("a() ?? (1 ?? b())", "a() ?? 1");
    fold("(a() ?? 1) ?? b()", "a() ?? 1 ?? b()");

    test_same("v = function(y) { x = (y ?? 1)() }");
    test_same("var y; x = (y.z ?? 1)()"); // "var y; x = (0, y.z)()" if y is not null or undefined
    test("var y; x = (null ?? y)()", "var y; x = y()");
    test("var y; x = (null ?? y.z)()", "var y; x = (0, y.z)()");
}

#[test]
fn test_fold_void() {
    fold_same("void 0");
    fold("void 1", "void 0");
    fold_same("void x");
    fold_same("void x()");
}

#[test]
fn test_fold_opt_chain() {
    // can't fold when optional part may execute
    fold_same("a = x?.y");
    fold_same("a = x?.()");

    // fold args of optional call
    fold("x = foo() ?. (true && bar())", "x = foo() ?.(bar())");
    fold("a() ?. (1 ?? b())", "a() ?. (1)");

    // test("({a})?.a.b.c.d()?.x.y.z", "a.b.c.d()?.x.y.z");

    fold("x = undefined?.y", "x = void 0");
    fold("x = null?.y", "x = void 0");
    fold("x = undefined?.[foo]", "x = void 0");
    fold("x = null?.[foo]", "x = void 0");
    fold("x = undefined?.()", "x = void 0");
    fold("x = null?.()", "x = void 0");
    fold("x = (foo(), null)?.y", "x = (foo(), void 0)");
    fold("x = (foo(), null)?.()", "x = (foo(), void 0)");

    // Nested: nullish base short-circuits the entire chain even when the
    // optional is not on the outermost element.
    fold("x = null?.foo.bar", "x = void 0");
    fold("x = ((null))?.foo", "x = void 0");
    fold("x = null?.foo()", "x = void 0");
    fold("x = null?.foo.bar.baz()", "x = void 0");
    fold("x = (foo(), null)?.bar.baz", "x = (foo(), void 0)");
}

#[test]
fn test_fold_opt_chain_non_nullish_base() {
    // https://github.com/oxc-project/oxc/issues/21923
    // Drop `?.` when the base is statically non-nullish.
    fold(r#"x = ("")?.foo"#, r#"x = ("").foo"#);
    fold("x = (1)?.foo", "x = (1).foo");
    fold("x = (1n)?.foo", "x = (1n).foo");
    fold("x = ({})?.foo", "x = ({}).foo");
    fold("x = ([])?.foo", "x = ([]).foo");
    fold("x = (() => 0)?.foo", "x = (() => 0).foo");
    fold("x = (function () {})?.foo", "x = (function () {}).foo");
    fold("x = (class {})?.foo", "x = (class {}).foo");
    fold("x = /a/?.flags", "x = /a/.flags");
    // Computed and optional-call forms.
    fold(r#"x = ({})?.["foo"]"#, "x = ({}).foo");
    // Fold chains with the IIFE inliner: (() => 0)?.() -> (() => 0)() -> 0
    fold("x = (() => 0)?.()", "x = 0");

    // Side effects on the base must be preserved.
    fold("x = (foo(), {})?.bar", "x = (foo(), {}).bar");

    // The outer `?.foo` cannot be dropped while the base still contains an
    // unresolved optional. `Number` may be shadowed by a primitive, in which
    // case `Number?.POSITIVE_INFINITY.foo` would throw.
    fold_same("x = Number?.POSITIVE_INFINITY?.foo");
    fold_same("x = Number?.NEGATIVE_INFINITY?.foo");
    test(
        "const Number = 1; x = Number?.POSITIVE_INFINITY?.foo",
        "const Number = 1; x = 1 .POSITIVE_INFINITY?.foo",
    );
    test(
        "const Number = 1; x = Number?.POSITIVE_INFINITY?.[foo()]",
        "const Number = 1; x = 1 .POSITIVE_INFINITY?.[foo()]",
    );
    test(
        "const Number = 1; x = Number?.POSITIVE_INFINITY?.(foo())",
        "const Number = 1; x = 1 .POSITIVE_INFINITY?.(foo())",
    );

    // Unknown bases are left alone.
    fold_same("x = b?.foo");
    fold_same("x = foo()?.bar");
    fold_same("x = new Foo()?.bar");

    // Nested chains: drop the inner `?.` when its base is non-nullish, even
    // when the outermost element is non-optional.
    fold("x = []?.foo.bar", "x = [].foo.bar");
    fold(r#"x = ("")?.foo.bar"#, r#"x = ("").foo.bar"#);
    fold("x = ({})?.foo()", "x = ({}).foo()");
    fold(r#"x = /a/?.test("a")"#, r#"x = /a/.test("a")"#);

    // Inner `?.` flips, outer `?.` keeps the chain wrapped.
    fold("x = ({})?.foo?.bar", "x = ({}).foo?.bar");
    fold("x = (() => 0)?.foo?.()", "x = (() => 0).foo?.()");

    // Nested ChainExpressions are flattened by a separate pass before this
    // fold sees the inner optional on a later compression iteration.
    fold("x = (({})?.foo)?.bar", "x = ({}).foo?.bar");
}

#[test]
fn test_fold_bitwise_op() {
    fold("x = 1 & 1", "x = 1");
    fold("x = 1 & 2", "x = 0");
    fold("x = 3 & 1", "x = 1");
    fold("x = 3 & 3", "x = 3");

    fold("x = 1 | 1", "x = 1");
    fold("x = 1 | 2", "x = 3");
    fold("x = 3 | 1", "x = 3");
    fold("x = 3 | 3", "x = 3");

    fold("x = 1 ^ 1", "x = 0");
    fold("x = 1 ^ 2", "x = 3");
    fold("x = 3 ^ 1", "x = 2");
    fold("x = 3 ^ 3", "x = 0");

    fold("x = -1 & 0", "x = 0");
    fold("x = 0 & -1", "x = 0");
    fold("x = 1 & 4", "x = 0");
    fold("x = 2 & 3", "x = 2");

    // make sure we fold only when we are supposed to -- not when doing so would
    // lose information or when it is performed on nonsensical arguments.
    fold("x = 1 & 1.1", "x = 1");
    fold("x = 1.1 & 1", "x = 1");
    fold("x = 1 & 3000000000", "x = 0");
    fold("x = 3000000000 & 1", "x = 0");

    // Try some cases with | as well
    fold("x = 1 | 4", "x = 5");
    fold("x = 1 | 3", "x = 3");
    fold("x = 1 | 1.1", "x = 1");
    // test_same("x = 1 | 3e9");

    // these cases look strange because bitwise OR converts unsigned numbers to be signed
    fold("x = 1 | 3000000001", "x = -1294967295");
    fold("x = 4294967295 | 0", "x = -1");

    fold("x = -1 | 0", "x = -1");
}

#[test]
fn test_fold_bitwise_op2() {
    fold("x = y & 1 & 1", "x = y & 1");
    fold("x = y & 1 & 2", "x = y & 0");
    fold("x = y & 3 & 1", "x = y & 1");
    fold("x = 3 & y & 1", "x = y & 1");
    fold("x = y & 3 & 3", "x = y & 3");
    fold("x = 3 & y & 3", "x = y & 3");

    fold("x = y | 1 | 1", "x = y | 1");
    fold("x = y | 1 | 2", "x = y | 3");
    fold("x = y | 3 | 1", "x = y | 3");
    fold("x = 3 | y | 1", "x = y | 3");
    fold("x = y | 3 | 3", "x = y | 3");
    fold("x = 3 | y | 3", "x = y | 3");

    fold("x = y ^ 1 ^ 1", "x = y | 0");
    fold("x = y ^ 1 ^ 2", "x = y ^ 3");
    fold("x = y ^ 3 ^ 1", "x = y ^ 2");
    fold("x = 3 ^ y ^ 1", "x = y ^ 2");
    fold("x = y ^ 3 ^ 3", "x = y | 0");
    fold("x = 3 ^ y ^ 3", "x = y | 0");

    fold("x = Infinity | NaN", "x=0");
    fold("x = 12 | NaN", "x=12");
}

#[test]
fn test_fold_bitwise_op_additional() {
    fold("x = null & 1", "x = 0");
    fold_same("x = (2 ** 31 - 1) | 1");
    fold_same("x = (2 ** 31) | 1");

    // https://github.com/oxc-project/oxc/issues/7944
    fold_same("(x - 1) & 1");
    fold_same("(y >> 3) & 7");
    fold("(y & 3) & 7", "y & 3");
    fold_same("(y | 3) & 7");
    fold("y | 3 & 7", "y | 3");
}

#[test]
fn test_fold_bitwise_not() {
    fold("~undefined", "-1");
    fold("~null", "-1");
    fold("~false", "-1");
    fold("~true", "-2");
    fold("~'1'", "-2");
    fold("~'-1'", "0");
    fold("~{}", "-1");
}

#[test]
fn test_fold_bit_shifts() {
    fold("x = 1 << 0", "x=1");
    fold("x = -1 << 0", "x=-1");
    fold("x = 1 << 1", "x=2");
    fold("x = 3 << 1", "x=6");
    fold("x = 1 << 8", "x=256");

    fold("x = 1 >> 0", "x=1");
    fold("x = -1 >> 0", "x=-1");
    fold("x = 1 >> 1", "x=0");
    fold("x = 2 >> 1", "x=1");
    fold("x = 5 >> 1", "x=2");
    fold("x = 127 >> 3", "x=15");
    fold("x = 3 >> 1", "x=1");
    fold("x = 3 >> 2", "x=0");
    fold("x = 10 >> 1", "x=5");
    fold("x = 10 >> 2", "x=2");
    fold("x = 10 >> 5", "x=0");

    fold("x = 10 >>> 1", "x=5");
    fold("x = 10 >>> 2", "x=2");
    fold("x = 10 >>> 5", "x=0");
    fold_same("x = -1 >>> 1");
    fold_same("x = -1 >>> 0");
    fold_same("x = -2 >>> 0");
    fold("x = 0x90000000 >>> 28", "x=9");

    fold("x = 0xffffffff << 0", "x=-1");
    fold("x = 0xffffffff << 4", "x=-16");
    fold("1 << 32", "1");
    fold("1 << -1", "1<<-1");
    fold("1 >> 32", "1");

    // Regression on #6161, ported from <https://github.com/tc39/test262/blob/05c45a4c430ab6fee3e0c7f0d47d8a30d8876a6d/test/language/expressions/unsigned-right-shift/S9.6_A2.2.js>.
    fold("-2147483647 >>> 0", "2147483649");
    fold("-2147483648 >>> 0", "2147483648");
    fold("-2147483649 >>> 0", "2147483647");
    fold("-4294967295 >>> 0", "1");
    fold("-4294967296 >>> 0", "0");
    fold("-4294967297 >>> 0", "4294967295");
    fold("4294967295 >>> 0", "4294967295");
    fold("4294967296 >>> 0", "0");
    fold("4294967297 >>> 0", "1");
    fold("8589934591 >>> 0", "4294967295");
    fold("8589934592 >>> 0", "0");
    fold("8589934593 >>> 0", "1");

    fold("x = -1 << 1", "x = -2");
    fold("x = -1 << 8", "x = -256");
    fold("x = -1 >> 1", "x = -1");
    fold("x = -2 >> 1", "x = -1");
    fold("x = -1 >> 0", "x = -1");
}

#[test]
fn test_string_add() {
    fold("x = 'a' + 'bc'", "x = 'abc'");
    fold("x = '\\ud800' + 'y'", "x = '\\ud800y'");
    fold("x = 'a' + 5", "x = 'a5'");
    fold("x = 5 + 'a'", "x = '5a'");
    fold("x = 'a' + 5n", "x = 'a5'");
    fold("x = 5n + 'a'", "x = '5a'");
    fold("x = 'a' + ''", "x = 'a'");
    fold("x = 'a' + foo()", "x = 'a'+foo()");
    fold("x = foo() + 'a' + 'b'", "x = foo()+'ab'");
    fold("x = (foo() + 'a') + 'b'", "x = foo()+'ab'"); // believe it!
    fold("x = foo() + 'a' + 'b' + 'cd' + bar()", "x = foo()+'abcd'+bar()");
    fold("x = foo() + 2 + 'b'", "x = foo()+2+\"b\""); // don't fold!
    fold("x = 1 + 2 + 'a' + 3 + 4 + 'b'", "x = '3a34b'");
    fold("x = 1 + 2 + 3 + 'a'", "x = '6a'");
    fold(r"x = 'a' + '\uD800' + '' + '\uDC00' + 'b'", r"x = 'a\u{10000}b'");

    // Don't merge string literals across a non-`+` inner operator: the inner string operand
    // is coerced numerically, so `(x - 'b') + 'c'` is `(x - NaN) + 'c'`, not `x + 'bc'`.
    fold_same("x = x - 'b' + 'c'");
    fold_same("x = x * 'b' + 'c'");
    fold_same("x = x % 'b' + 'c'");
    fold_same("x = (x & 'b') + 'c'");

    fold("x = foo() + 'a' + 2", "x = foo()+\"a2\"");
    fold("x = '' + null", "x = 'null'");
    fold("x = true + '' + false", "x = 'truefalse'");
    fold("x = '' + []", "x = ''");
    fold("x = foo() + 'a' + 1 + 1", "x = foo() + 'a11'");
    fold("x = 1 + 1 + 'a'", "x = '2a'");
    fold("x = 1 + 1 + 'a'", "x = '2a'");
    fold("x = 'a' + (1 + 1)", "x = 'a2'");
    fold("x = '_' + p1 + '_' + ('' + p2)", "x = '_' + p1 + '_' + p2");
    fold("x = 'a' + ('_' + 1 + 1)", "x = 'a_11'");
    fold("x = 'a' + ('_' + 1) + 1", "x = 'a_11'");
    // fold("x = 1 + (p1 + '_') + ('' + p2)", "x = 1 + (p1 + '_') + p2");
    // fold("x = 1 + p1 + '_' + ('' + p2)", "x = 1 + p1 + '_' + p2");
    fold("x = 1 + 'a' + p1", "x = '1a' + p1");
    // fold("x = (p1 + (p2 + 'a')) + 'b'", "x = (p1 + (p2 + 'ab'))");
    fold("'a' + ('b' + p1) + 1", "'ab' + p1 + 1");
    fold("x = 'a' + ('b' + p1 + 'c')", "x = 'ab' + p1 + 'c'");
    fold("void 0 + ''", "'undefined'");

    fold("`${a}` + `${b}`", "`${a}${b}`");
    fold("`${a}` + `${b}b`", "`${a}${b}b`");
    fold("`${a}` + `b${b}`", "`${a}b${b}`");
    fold("`${a}a` + `${b}`", "`${a}a${b}`");
    fold("`${a}a` + `${b}b`", "`${a}a${b}b`");
    fold("`${a}a` + `b${b}`", "`${a}ab${b}`");
    fold("`a${a}` + `${b}`", "`a${a}${b}`");
    fold("`a${a}` + `${b}b`", "`a${a}${b}b`");
    fold("`a${a}` + `b${b}`", "`a${a}b${b}`");
    fold("foo() + `${a}` + `${b}`", "foo() + `${a}${b}`");

    fold_same("x = 'a' + (4 + p1 + 'a')");
    fold_same("x = p1 / 3 + 4");
    fold_same("foo() + 3 + 'a' + foo()");
    fold("x = 'a' + ('b' + p1 + p2)", "x = 'ab' + p1 + p2");
    fold_same("x = 1 + ('a' + p1)");
    fold_same("x = p1 + '' + p2");
    fold_same("x = 'a' + (1 + p1)");
    fold_same("x = (p2 + 'a') + (1 + p1)");
    fold_same("x = (p2 + 'a') + (1 + p1 + p2)");
    fold_same("x = (p2 + 'a') + (1 + (p1 + p2))");
}

#[test]
fn test_fold_arithmetic() {
    fold("1n+ +1n", "1n + +1n");
    fold("1n- -1n", "1n - -1n");
    fold("a- -b", "a - -b");
}

#[test]
fn test_fold_arithmetic_infinity() {
    fold("x=-Infinity-2", "x=-1e400");
    fold("x=Infinity-2", "x=1e400");
    fold("x=Infinity*5", "x=1e400");
    fold("x = Infinity ** 2", "x = 1e400");
    fold("x = Infinity ** -2", "x = 0");

    fold("x = Infinity % Infinity", "x = NaN");
    fold("x = Infinity % 0", "x = NaN");
}

#[test]
fn test_fold_add() {
    fold("x = 10 + 20", "x = 30");
    fold_same("x = y + 10 + 20");
    fold("x = 1 + null", "x = 1");
    fold("x = null + 1", "x = 1");
}

#[test]
fn test_fold_add_sequence_ending_in_object() {
    test_smallest("const u = true + (foo, []); log(u)", "!0 + (foo, []), log('true')");
    test_smallest("const u = true + (foo, [void 0]); log(u)", "!0 + (foo, [void 0]), log('true')");
    test_smallest("const u = true + (foo, [null]); log(u)", "!0 + (foo, [null]), log('true')");
    test_smallest("const u = true + (foo, [,]); log(u)", "!0 + (foo, [,]), log('true')");
    test_smallest("const u = true + (foo, [1]); log(u)", "!0 + (foo, [1]), log('true1')");
    test_smallest(
        "const u = true + (foo, {}); log(u)",
        "!0 + (foo, {}), log('true[object Object]')",
    );
    test_smallest("const u = null + (foo, [1]); log(u)", "null + (foo, [1]), log('null1')");
    test_smallest(
        "const u = undefined + (foo, {}); log(u)",
        "void 0 + (foo, {}), log('undefined[object Object]')",
    );
    test_smallest("const u = 1 + (foo, []); log(u)", "1 + (foo, []), log('1')");
}

#[test]
fn test_fold_numeric_expression_only_if_shorter() {
    // https://github.com/oxc-project/oxc/issues/24863
    fold_same("0.1 + 0.05");
    fold_same("0.7 + 0.1");
    fold_same("0.3 - 0.1");
    fold("0.1 + (0.2 - 0.1) * 0.5", "0.1 + 0.05");
    fold("0.7 + (0.9 - 0.7) * 0.5", "0.8");
    fold_same("1e3 + 1e-10");
    fold("1e12 + 1e12", "2e12");
    fold("1e12 - 1e12", "0");

    // Compare against the original expression, not the longer value of a nested operand.
    fold_same("0 + (0.1 + 0.05)");

    // Do not evaluate across an operand with side effects.
    fold_same("f() + 0.05");
}

#[test]
fn test_fold_sub() {
    fold("x = 10 - 20", "x = -10");
    fold("x = '0x10 ' - 0", "x = 16");
}

#[test]
fn test_fold_multiply() {
    fold("x = 2.25 * 3", "x = 6.75");
    fold("x = '1 ' * 2", "x = 2");
    fold_same("z = x * y");
    fold_same("x = f() * 2");
    fold_same("x = y * 5");
    fold("x = null * undefined", "x = NaN");
    fold("x = null * 1", "x = 0");
    fold("x = (null - 1) * 2", "x = -2");
    fold("x = (null + 1) * 2", "x = 2");
    // test("x = y + (z * 24 * 60 * 60 * 1000)", "x = y + z * 864E5");
    fold("x = y + (z & 24 & 60 & 60 & 1000)", "x = y + (z & 8)");
    fold("x = -1 * -1", "x = 1");
    fold("x = 1 * -1", "x = -1");
    fold("x = 255 * 255", "x = 65025");
    fold("x = -255 * 255", "x = -65025");
    fold("x = -255 * -255", "x = 65025");
    fold("x = 256 * 255", "x = 65280");
    fold_same("x = 63.99218702310463 ** 2 * 2");
}

#[test]
fn test_fold_division() {
    fold("x = Infinity / Infinity", "x = NaN");
    fold("x = Infinity / 0", "x = 1e400");
    // `1 / 0` is the canonical printed spelling of Infinity and is kept as-is.
    fold_same("x = 1 / 0");
    fold_same("x = -1 / 0");
    // A negative-zero divisor is not canonical and can still be folded.
    fold("x = 1 / -0", "x = -1e400");
    fold("x = -1 / -0", "x = 1e400");
    fold("x = 0 / 0", "x = NaN");
    fold("x = 360 / 360", "x = 1");
    fold("x = 10.5 / 0.75", "x = 14");
    fold("x = -10.5 / 0.75", "x = -14");
    fold("x = 0 / -1", "x = -0");
    fold("x = -0 / 1", "x = -0");
    fold("x = -5e-324 / 2", "x = -0");
    fold("x = 9007199254740992 / 2", "x = 4503599627370496");
    fold("x = 1 / 2", "x = .5");
    fold("x = 1 / 10", "x = .1");
    fold("x = 2 / 4", "x = .5");
    fold("x = -1 / 2", "x = -.5");
    fold("x = 3 / 2", "x = 1.5");
    fold("x = 1e-323 / 2", "x = 5e-324");
    fold("x = 9007199254740991 / 0.5", "x = 18014398509481982");
    fold("x = 1 / 3 / Infinity", "x = 0");
    fold("x = 1 / 3 / -Infinity", "x = -0");

    fold_same("x = 1 / 3");
    fold_same("x = 1 / 8");
    fold_same("x = 0.3 / 0.1");
    fold_same("x = 1 / 1e-15");
    fold_same("x = f() / 2");
    fold("x = (void f()) / 1", "x = +void f()");
    fold_same("x = ({ valueOf: f }) / 2");
    fold_same("x = 4n / 2n");
    fold_same("x = 4n / 2");
    fold_same("x = 4n / 0n");
    fold_same("x = y / 2 / 4");
    fold_same("x = 4 ** .5 / 2");
    fold_same("x = 63.99218702310463 ** 2 / 4095");
}

#[test]
fn test_fold_remainder() {
    fold("x = 3 % 2", "x = 1");
    fold("x = 3 % -2", "x = 1");
    fold("x = -1 % 3", "x = -1");
    fold("x = -1 % 1", "x = -0");
    fold("x = 5.5 % 1.5", "x = 1");
    fold("x = 1 % 0", "x = NaN");
    fold("x = 0 % 0", "x = NaN");

    fold_same("x = 18014398509481982 % 18014398509481984");
    fold_same("x = 0.3 % 0.1");
    fold_same("x = f() % 2");
    fold_same("x = 1 % f()");
    fold_same("x = 5n % 2n");
    fold_same("x = 4n % 3n");
}

#[test]
fn test_fold_exponential() {
    fold("x = 2 ** 3", "x = 8");
    fold("x = 10 ** 4", "x = 1e4");
    fold("x = (-2) ** 3", "x = -8");

    fold_same("x = 0.5 ** -2");
    fold_same("x = 4 ** 0.5");
    fold_same("x = (-5e-324) ** 3");
    fold_same("x = 2 ** -3");
    fold_same("x = 2 ** 50");
    fold_same("x = 2 ** 55");
    fold_same("x = 1e8 ** 2");
    fold_same("x = 3 ** -1");
    fold_same("x = f() ** 2");
    fold_same("x = 2 ** f()");
    fold_same("x = ({ valueOf: f }) ** 2");
    fold_same("x = 2n ** 3n");
    fold_same("x = 2n ** 3");
    fold_same("x = 2 ** 3n");
    fold_same("x = (void f()) ** 0");
    test_same("function f(Infinity) {\n\treturn Infinity ** 0;\n}");
    fold_same("x = (-1) ** 0.5");
    fold("x = (-0) ** 3", "x = -0");
    fold("x = null ** 0", "x = 1");
}

/// `Number::exponentiate` is not IEEE 754 `pow`. It returns `NaN` whenever the
/// exponent is `NaN`, and whenever the base has magnitude `1` and the exponent
/// is infinite — both cases where `pow` is specified to return `1`.
///
/// <https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Exponentiation>
#[test]
fn test_fold_exponential_disagrees_with_ieee_pow() {
    fold("x = 1 ** Infinity", "x = NaN");
    fold("x = 1 ** -Infinity", "x = NaN");
    fold("x = (-1) ** Infinity", "x = NaN");
    fold("x = (-1) ** -Infinity", "x = NaN");
    fold("x = true ** Infinity", "x = NaN");
    fold("x = 1 ** NaN", "x = NaN");
    fold("x = (-1) ** NaN", "x = NaN");

    // The cases `pow` and `Number::exponentiate` agree on.
    fold("x = 2 ** Infinity", "x = 1e400");
    fold("x = 2 ** NaN", "x = NaN");
    fold("x = NaN ** 0", "x = 1");
    fold("x = Infinity ** 0", "x = 1");
}

#[test]
fn test_fold_arithmetic_undefined_null_operands() {
    // `undefined` has no literal form (it prints as `void 0`), so it never
    // satisfied the two-numeric-literals extraction; these folds see through
    // ToNumber(undefined) = NaN / ToNumber(null) = 0 instead. terser folds
    // all of these.
    fold("x = void 0 * 2", "x = NaN");
    fold("x = void 0 - 1", "x = NaN");
    fold("x = 2 / void 0", "x = NaN");
    fold("x = void 0 % 2", "x = NaN");
    fold("x = (void 0) ** 2", "x = NaN");
    fold("x = null * 2", "x = 0");
    fold("x = '2' * '3'", "x = 6");
    fold("x = true * 5", "x = 5");
    // A tracked constant resolves through the same evaluator path, so the
    // implicit undefined of `let a;` folds without being textually inlined.
    test("let a; NOOP(a * 2)", "let a; NOOP(NaN)");
    // An operand with side effects must not fold even though ToNumber of
    // the other side is known.
    fold_same("x = f() * 0");
    // Mixing BigInt and Number throws at runtime; ToNumber of a BigInt bails.
    fold_same("x = 1n * 2");
}

#[test]
fn test_fold_non_finite_result_with_shadowed_global() {
    // A NaN result is materialized as a numeric literal that codegen prints
    // as the identifier `NaN`; a local `let NaN` binding captures it and
    // changes what the function returns. Same shape for `Infinity`. The fold
    // must bail when the corresponding global name is shadowed.
    test_same("function f() {\n\tlet NaN = 1;\n\treturn 0 / 0;\n}");
    test_same("function f() {\n\tlet Infinity = 1;\n\treturn 1 / 0;\n}");
}

#[test]
fn test_fold_shift_left() {
    fold("1 << 3", "8");
    fold("1.2345 << 0", "1");
    fold_same("1 << 24");
}

#[test]
fn test_fold_shift_right() {
    fold("2147483647 >> -32.1", "2147483647");
}

#[test]
fn test_fold_shift_right_zero_fill() {
    fold("10 >>> 1", "5");
    fold_same("-1 >>> 0");
}

#[test]
fn test_fold_left() {
    fold("(+x - 1) + 2", "x - 1 + 2"); // not yet
    fold("(+x & 1) & 2", "x & 0");
}

#[test]
fn test_fold_array_length() {
    // Can fold
    fold("[].length", "0");
    fold("[1,2,3].length", "3");
    // test("x = [a,b].length", "x = 2");
    fold("'abc'['length']", "3");

    // Not handled yet
    fold("[,,1].length", "3");

    // Foldable after constant spread elements are inlined
    fold("[...[1, 2, 3]].length", "3");

    // Cannot fold
    fold("[foo(), 0].length", "[foo(),0].length");
    fold_same("y.length");
}

#[test]
fn test_fold_string_length() {
    // Can fold basic strings.
    fold("x = ''.length", "x = 0");
    fold("x = '123'.length", "x = 3");

    // Test Unicode escapes are accounted for.
    fold("x = '123\\u01dc'.length", "x = 4");
}

#[test]
fn test_fold_instance_of() {
    // Non object types are never instances of anything.
    fold("64 instanceof Object", "!1");
    fold("64 instanceof Number", "!1");
    fold("'' instanceof Object", "!1");
    fold("'' instanceof String", "!1");
    fold("true instanceof Object", "!1");
    fold("true instanceof Boolean", "!1");
    fold("!0 instanceof Object", "!1");
    fold("!0 instanceof Boolean", "!1");
    fold("false instanceof Object", "!1");
    fold("null instanceof Object", "!1");
    fold("undefined instanceof Object", "!1");
    fold("NaN instanceof Object", "!1");
    fold("Infinity instanceof Object", "!1");

    // Array and object literals are known to be objects.
    fold("[] instanceof Object", "!0");
    fold("({}) instanceof Object", "!0");

    // These cases is foldable, but no handled currently.
    fold_same("new Foo() instanceof Object");
    // These would require type information to fold.
    fold_same("[] instanceof Foo");
    fold_same("({}) instanceof Foo");

    fold("(function() {}) instanceof Object", "!0");

    // An unknown value should never be folded.
    fold_same("x instanceof Foo");
    test_same("v = function(x) { foo(x instanceof Object) }");
    fold_same("x instanceof Object");
    fold_same("0 instanceof Foo");
}

#[test]
fn test_fold_instance_of_additional() {
    fold("(typeof {}) instanceof Object", "!1");
    fold("(+{}) instanceof Number", "!1");
    fold_same("({ __proto__: null }) instanceof Object");
    fold("/foo/ instanceof Object", "!0");
    fold("(() => {}) instanceof Object", "!0");
    fold("(function(){}) instanceof Object", "!0");
    fold("(class{}) instanceof Object", "!0");
}

#[test]
fn test_instance_of_preserves_left_side_effects() {
    for constructor in ["Object", "Number", "Boolean", "String", "Array"] {
        for left in ["foo() > 0", "!foo()", "[foo()]", "class { static value = foo() }"] {
            fold_same(&format!("({left}) instanceof {constructor}"));
            test_same(&format!("({left}) instanceof {constructor};"));
        }
    }
    test(
        "function main() { var log = []; return [(log.push(1) > 0) instanceof Object, log]; } console.log(JSON.stringify(main()));",
        "function main() { var log = []; return [log.push(1) > 0 instanceof Object, log]; } console.log(JSON.stringify(main()));",
    );
}

#[test]
fn test_fold_left_child_op() {
    fold("x & Infinity & 2", "x & 0");
    fold("x - Infinity - 2", "x - 1e400 - 2"); // FIXME: want "x-1e400"
    fold("x - 1 + Infinity", "x - 1 + 1e400");
    fold_same("x - 2 + 1");
    fold_same("x - 2 + 3");
    fold_same("1 + x - 2 + 1");
    fold_same("1 + x - 2 + 3");
    fold_same("1 + x - 2 + 3 - 1");
    fold("f(x)-0", "+f(x)");
    fold("x-0-0", "+x");
    fold_same("x+2-2+2");
    fold_same("x+2-2+2-2");
    fold_same("x-2+2");
    fold_same("x-2+2-2");
    fold_same("x-2+2-2+2");

    fold_same("1+x-0-na_n");
    fold_same("1+f(x)-0-na_n");
    fold_same("1+x-0+na_n");
    fold_same("1+f(x)-0+na_n");

    fold_same("1+x+na_n"); // unfoldable
    fold_same("x+2-2"); // unfoldable
    fold_same("x+2"); // nothing to do
    fold_same("x-2"); // nothing to do
}

#[test]
fn test_associative_fold_constants_with_variables() {
    // mul and add should not fold
    fold_same("alert(x * 12 * 20)");
    fold_same("alert(12 * x * 20)");
    fold_same("alert(x + 12 + 20)");
    fold_same("alert(12 + x + 20)");
    fold("alert(x & 12 & 20)", "alert(x & 4)");
    fold("alert(12 & x & 20)", "alert(x & 4)");
}

// https://github.com/rolldown/rolldown/issues/10656
#[test]
fn test_does_not_duplicate_large_tracked_strings_when_folding_addition() {
    test_same(
        "const p = 'PAYLOADpayload0123456789PAYLOADpayload0123456789'; export const a = atob(p); export const b = 'y' + p;",
    );
    test(
        "const p = 'PAYLOADpayload0123456789PAYLOADpayload0123456789'; export const a = atob(p); export const b = 'x' + ('y' + p);",
        "const p = 'PAYLOADpayload0123456789PAYLOADpayload0123456789'; export const a = atob(p); export const b = 'xy' + p;",
    );

    // A large string with one read is still inlineable and foldable.
    test(
        "const p = 'PAYLOADpayload0123456789PAYLOADpayload0123456789'; export const b = 'y' + p;",
        "const p = 'PAYLOADpayload0123456789PAYLOADpayload0123456789'; export const b = 'yPAYLOADpayload0123456789PAYLOADpayload0123456789';",
    );

    // Small tracked strings remain cheap enough to inline and fold.
    test(
        "const p = 'abc'; export const a = atob(p); export const b = 'y' + p;",
        "const p = 'abc'; export const a = atob('abc'); export const b = 'yabc';",
    );
}

#[test]
fn test_long_mixed_string_addition_chain_does_not_blow_up_arena() {
    let chunk = "x".repeat(256);
    // `'xxx...' + part + 'xxx...' + ...` (255 terms)
    let expr = format!("'{chunk}'{}", format!(" + part + '{chunk}'").repeat(127));
    // `export const part = 'xxx...'; export const result = 'xxx...' + part + ...;`
    let source = format!("export const part = '{chunk}'; export const result = {expr};");

    for dce_only in [true, false] {
        let allocator = Allocator::default();
        let ret = Parser::new(&allocator, &source, SourceType::mjs()).parse();
        let mut program = ret.program;
        if dce_only {
            Compressor::new(&allocator).dead_code_elimination(&mut program, default_options());
        } else {
            Compressor::new(&allocator).build(&mut program, default_options());
        }
        assert!(allocator.used_bytes() < 16 * 1024 * 1024);
        assert!(Codegen::new().build(&program).code.contains("part"));
    }
}

#[test]
fn test_long_addition_chains_stay_linear_in_arena() {
    let chunk = "x".repeat(256);

    let mut mixed_expr = format!("'{chunk}'");
    for i in 1..1000 {
        if i % 2 == 1 {
            mixed_expr.push_str(" + part");
        } else {
            mixed_expr.push_str(" + '");
            mixed_expr.push_str(&chunk);
            mixed_expr.push('\'');
        }
    }
    let mixed_source =
        format!("export const part = '{chunk}'; export const result = {mixed_expr};");

    let mut literal_expr = format!("'{chunk}'");
    for _ in 1..1000 {
        literal_expr.push_str(" + '");
        literal_expr.push_str(&chunk);
        literal_expr.push('\'');
    }
    let literal_source = format!("export const result = {literal_expr};");

    for (label, source, expect_part) in
        [("mixed", &mixed_source, true), ("literal", &literal_source, false)]
    {
        for dce_only in [true, false] {
            let allocator = Allocator::default();
            let ret = Parser::new(&allocator, source, SourceType::mjs()).parse();
            assert!(ret.diagnostics.is_empty());
            let mut program = ret.program;
            let compressor = Compressor::new(&allocator);
            if dce_only {
                compressor.dead_code_elimination(&mut program, default_options());
            } else {
                compressor.build(&mut program, default_options());
            }
            let used_bytes = allocator.used_bytes();
            assert!(
                used_bytes < 4 * 1024 * 1024,
                "{label} arena allocation too large (dce_only={dce_only}): {used_bytes} bytes",
            );
            let code = Codegen::new().build(&program).code;
            if expect_part {
                assert!(code.contains("part"), "expected non-inlineable chain to stay unfolded");
            } else {
                assert!(!code.contains(" + "), "expected literal chain to fold into one string");
            }
        }
    }
}

#[test]
fn test_fold_add_chains() {
    // Partial literal runs around a non-inlineable tracked constant.
    test(
        "const part = '1234567890'; export const a = atob(part), out = 'x' + 'y' + part + 'a' + 'b';",
        "const part = '1234567890'; export const a = atob(part), out = 'xy' + part + 'ab';",
    );
    // Non-string prefixes before a string phase.
    fold("x = 1 + 2 + foo() + 'a' + 'b'", "x = 3 + foo() + 'ab'");
    fold("x = 1 + 2 + 'a' + 'b'", "x = '3ab'");
    fold("x = 1 / 3 + 1 / 3 + 1 / 3", "x = 1");
    fold("x = 1 / 3 + 1 / 3 + 'a'", "x = '0.6666666666666666a'");
    fold("x = 1 + 2 + typeof y", "x = 3 + typeof y");
    fold_same("x = 0.1 + 0.2 + typeof y");
    fold("x = 1 + 2 + `${y}`", "x = `3${y}`");
    test(
        "const p = '1234567890'; export const a = atob(p), b = atob(p), out = 1 + 2 + p;",
        "const p = '1234567890'; export const a = atob(p), b = atob(p), out = 3 + p;",
    );
    test_same(
        "const p = '1234567890'; export const a = atob(p), b = atob(p), out = 0.1 + 0.2 + p;",
    );
    test(
        "const part = 'abcd'; export const a = atob(part), b = atob(part), out = 1 + 2 + part;",
        "const part = 'abcd'; export const a = atob(part), b = atob(part), out = 3 + part;",
    );
    // Suffix folding preserves untouched prefixes and drops redundant empty strings.
    fold("x = 'a' + foo() + bar() + 'b' + 'c'", "x = 'a' + foo() + bar() + 'bc'");
    fold("x = 'a' + foo() + '' + ''", "x = 'a' + foo()");
    // Small non-inlineable tracked constants absorb only when overall output shrinks.
    test(
        "const p = 'abcd'; export const a = atob(p), b = 'x' + p + 'y';",
        "const p = 'abcd'; export const a = atob('abcd'), b = 'xabcdy';",
    );
    test(
        "const p = 'abcd'; export const a = atob(p), b = atob(p), c = 'x' + p + 'y';",
        "const p = 'abcd'; export const a = atob(p), b = atob(p), c = 'xabcdy';",
    );
    test(
        "const p = 'abcd'; export const a = atob(p), b = 'x' + 'y' + p;",
        "const p = 'abcd'; export const a = atob(p), b = 'xy' + p;",
    );
    // Folding a tracked constant in a non-string prefix prunes its reference.
    test(
        "const n = 1000; export const a = atob(n), b = n + 1 + foo() + 'a' + 'b';",
        "const n = 1000; export const a = atob(1000), b = 1001 + foo() + 'ab';",
    );
    // Reassigned bindings must never be absorbed as tracked constants.
    test_same("let p = 'abcd'; foo() && (p = 'efgh'); export const a = 'x' + p + 'y';");
    // Template-literal chains fold literals and avoid duplicating large tracked constants.
    fold("x = `${a}x` + 'y' + 'z'", "x = `${a}xyz`");
    fold("x = a + 'b' + `${c}d`", "x = a + `b${c}d`");
    test_same("const part = '1234567890'; export const a = atob(part), out = `${foo}` + part;");
    test(
        "const big = '12345678901234567890'; export const a = atob(big), b = atob(big), out = 'x' + (big + 'y') + 'z';",
        "const big = '12345678901234567890'; export const a = atob(big), b = atob(big), out = 'x' + big + 'yz';",
    );
    test(
        "const big = '12345678901234567890'; export const a = atob(big), b = atob(big), out = `${foo}` + (big + 'y');",
        "const big = '12345678901234567890'; export const a = atob(big), b = atob(big), out = `${foo}` + big + 'y';",
    );
    // Kept known-method calls whose folded literal is longer are not expanded in chains.
    fold(
        "x = 'aaaaaaa'.replaceAll('a', 'aaaaaaa') + 'b' + 'c'",
        "x = 'aaaaaaa'.replaceAll('a', 'aaaaaaa') + 'bc'",
    );
    fold_same("x = 'a' + 'aaaaaaa'.replaceAll('a', 'aaaaaaa') + 'b'");
    fold(
        "x = 1 + 2 + 'aaaaaaa'.replaceAll('a', 'aaaaaaa')",
        "x = 3 + 'aaaaaaa'.replaceAll('a', 'aaaaaaa')",
    );
    fold_same("x = `${foo}` + 'aaaaaaa'.replaceAll('a', 'aaaaaaa')");
    // `delete` on a string-typed identifier must not fold `delete (p + '' + '')` to `delete p`.
    test(
        "const p = '1234567890'; export const a = atob(p), b = atob(p), c = delete (p + '' + '');",
        "const p = '1234567890'; export const a = atob(p), b = atob(p), c = !0;",
    );
    // Chains whose first string is only discovered via constant evaluation (e.g. in DCE mode).
    let allocator = Allocator::default();
    let ret = Parser::new(
        &allocator,
        "export const x = String.fromCharCode(65) + 1 + 2;",
        SourceType::mjs(),
    )
    .parse();
    assert!(ret.diagnostics.is_empty());
    let mut program = ret.program;
    Compressor::new(&allocator).dead_code_elimination(&mut program, default_options());
    assert_eq!(Codegen::new().build(&program).code, "export const x = \"A12\";\n");
}

#[test]
fn test_to_number() {
    fold("x = +''", "x = 0");
    fold("x = +'+Infinity'", "x = 1e400");
    fold("x = +'-Infinity'", "x = -1e400");

    for op in ["", "+", "-"] {
        for s in ["inf", "infinity", "INFINITY", "InFiNiTy"] {
            fold(&format!("x = +'{op}{s}'"), "x = NaN");
        }
    }
}

#[test]
fn test_number_constructor() {
    fold("Number(undefined)", "NaN");
    fold("Number(void 0)", "NaN");
    fold("Number(null)", "0");
    fold("Number(true)", "1");
    fold("Number(false)", "0");
    fold("Number('a')", "NaN");
    fold("Number('1')", "1");
    test_same("var Number; NOOP(Number(1))");
}

#[test]
fn test_fold_useless_string_addition() {
    fold_same("typeof foo");
    fold_same("typeof foo + '123'");
    fold("typeof foo + ''", "typeof foo");
    fold("'' + typeof foo", "typeof foo");
    fold("typeof foo + ``", "typeof foo");
    fold("`` + typeof foo", "typeof foo");
    fold("typeof foo + []", "typeof foo");
    fold("[] + typeof foo", "typeof foo");
    fold("(foo ? 'a' : 'b') + ''", "foo ? 'a' : 'b'");
    fold_same("typeof foo - ''");
}

#[test]
fn test_fold_same_typeof() {
    fold("typeof foo === typeof bar", "typeof foo == typeof bar");
    fold("typeof foo !== typeof bar", "typeof foo != typeof bar");
    fold("typeof foo === typeof foo", "!0");
    fold("typeof foo !== typeof foo", "!1");
    fold("typeof foo.bar === typeof foo.bar", "typeof foo.bar == typeof foo.bar");
    fold("typeof foo.bar !== typeof foo.bar", "typeof foo.bar != typeof foo.bar");
}

#[test]
fn test_fold_invalid_typeof_comparison() {
    fold("typeof foo == 123", "!1");
    fold("typeof foo == '123'", "!1");
    fold("typeof foo === null", "!1");
    fold("typeof foo === undefined", "!1");
    fold("typeof foo !== 123", "!0");
    fold("typeof foo !== '123'", "!0");
    fold("typeof foo != null", "!0");
    fold("typeof foo != undefined", "!0");
    fold("typeof foo === 'string'", "typeof foo == 'string'");
    fold("typeof foo === 'number'", "typeof foo == 'number'");

    // strict equality with an object is always false
    fold("typeof foo === [1]", "!1");
    fold("typeof foo !== [1]", "!0");
    fold("typeof foo === ['object']", "!1");
    // but loose equality with an object can be true via ToPrimitive:
    // `typeof foo == ['object']` is true when foo is an object
    fold_same("typeof foo == ['object']");
    fold_same("typeof foo != ['object']");
    fold_same("typeof foo == ['function']");
    fold_same("typeof foo == [['object']]");
    fold_same("typeof foo == { toString: () => 'object' }");
    fold_same("typeof foo == [x]");
    // folds when the object's string value is statically known
    // to not be a typeof result
    fold("typeof foo == [1]", "!1");
    fold("typeof foo == ['x']", "!1");
    fold("typeof foo == []", "!1");
    fold("typeof foo == [1, 2]", "!1");
    fold("typeof foo == {}", "!1");
}

#[test]
fn test_fold_keep_side_effects_in_typeof_comparison() {
    fold_same("typeof f() == 1");
    fold("typeof f() === 'asd'", "typeof f() == 'asd'");
    fold_same("typeof x === [f()]");
}

#[test]
fn test_issue_8782() {
    fold("+(void unknown())", "+void unknown()");
}

#[test]
fn test_fold_delete() {
    fold("delete 0", "!0");
    fold("delete 1", "!0");
    fold("delete 1n", "!0");
    fold("delete (+'x')", "!0");
    fold("delete (1 / -1)", "!0");
    fold("delete (5 / 0)", "!0");
    fold("delete (1 / 0)", "!0");
    fold("delete (0 / -0)", "!0");
    fold("delete (-1 / 0)", "!0");
    fold("delete (0 / 0)", "!0");
    fold("delete (Infinity / Infinity)", "!0");
    fold("delete (NaN / 0)", "!0");
    fold("delete (1 / NaN)", "!0");
    fold("delete undefined", "!1");
    fold("delete NaN", "!1");
    fold("delete Infinity", "!1");
    fold("delete -Infinity", "!0");
    fold("delete void 0", "!0");
    fold("delete +a", "(+a, !0)");
    fold("delete void a", "(a, !0)");
    fold("delete Math.sqrt(-1)", "!0");
    fold("delete Math.sqrt(0)", "!0");
    fold("delete Number('a')", "!0");
    fold("delete 'a'", "!0");
    fold("delete (0, NaN)", "!0");
    fold("delete (0, Infinity)", "!0");
    fold("delete true", "!0");
    fold("delete false", "!0");
    fold("delete null", "!0");
    fold("delete (0, x)", "(x, !0)");

    fold("delete a()", "(a(), !0)");
    fold("delete new a()", "(new a(), !0)");
    fold("delete a.b()", "(a.b(), !0)");

    fold_same("delete a");
    fold_same("delete a().b");
    fold_same("delete a()?.b");
    fold_same("delete new a().b");
    fold_same("delete new a()?.b");
    fold_same("delete a[0]");
    fold_same("delete a?.[0]");
    fold_same("delete a.b");
    fold_same("delete a?.b");
    fold_same("delete a?.b()");

    fold_same("function(NaN){ return delete NaN; }");
}

#[test]
fn test_inline_values_in_template_literal() {
    fold("`foo${1}`", "'foo1'");
    fold("`foo${1}bar`", "'foo1bar'");
    fold("`foo${1}bar${2}baz`", "'foo1bar2baz'");
    fold("`foo${1}bar${2}baz${3}qux`", "'foo1bar2baz3qux'");
    fold("`foo${1}${i}`", "`foo1${i}`");
    fold("`foo${'${}'}`", "'foo${}'");
    fold("`foo${'${}'}${i}`", "`foo\\${}${i}`");
    fold_same("foo`foo${1}bar`");
}

#[test]
fn test_inline_nested_template_literals() {
    fold("`${x} ${`A ${r}`}`", "`${x} A ${r}`");
    fold("`a${`b${c}d`}e`", "`ab${c}de`");
    fold("`a${`b${c}d${e}f`}g${h}`", "`ab${c}d${e}fg${h}`");
    fold("`a${`b${`c${d}e`}f`}g`", "`abc${d}efg`");
    fold("`${a()}${`${b()}`}${c()}`", "`${a()}${b()}${c()}`");
    fold_same("`a${tag`b${c}d`}e`");
    fold_same("tag`a${`b${c}d`}e`");
    fold(r"`$${`{${a}`}`", r"`$\{${a}`");
    fold(r"`${`${a}$`}{b`", r"`${a}$\{b`");
    fold(r"`\0${`1${a}`}`", "`\x001${a}`");
    fold(r"`a${`b${c}$`}${`{${d}e`}f`", r"`ab${c}$\{${d}ef`");
    test(
        r"function f() { let y; y = 'Q'; return `\u0061${`b${y}c`}\u0064` }",
        "function f() { let y = 'Q'; return 'abQcd' }",
    );
    test(
        r"function f() { let y; y = 'Q'; return `\u0061${`b${y}$`}${`{${y}`}\u0064` }",
        "function f() { let y = 'Q'; return 'abQ${Qd' }",
    );
}

#[test]
fn inline_nested_template_literals_preserves_quasi_mappings() {
    let source = "export function demo(x, y) { return `${x}${`INNER${y}`}OUTER`; }";
    let allocator = Allocator::default();
    let ret = Parser::new(&allocator, source, SourceType::mjs()).parse();
    assert!(ret.diagnostics.is_empty());
    let mut program = ret.program;
    Compressor::new(&allocator).build(&mut program, default_options());
    let result = Codegen::new()
        .with_options(CodegenOptions {
            source_map_path: Some("test.js".into()),
            ..CodegenOptions::minify()
        })
        .build(&program);
    assert_eq!(result.code, "export function demo(x,y){return`${x}INNER${y}OUTER`}");
    let map = result.map.unwrap();
    for text in ["INNER", "OUTER"] {
        let src_col = u32::try_from(source.find(text).unwrap()).unwrap();
        let dst_col = u32::try_from(result.code.find(text).unwrap()).unwrap();
        assert!(
            map.get_tokens().any(|token| {
                (token.get_src_line(), token.get_src_col()) == (0, src_col)
                    && (token.get_dst_line(), token.get_dst_col()) == (0, dst_col)
            }),
            "missing mapping for {text}"
        );
    }
}

#[test]
fn template_joins_preserve_raw_boundaries() {
    fold(r#"x = `${z}$` + "{a}\uD800""#, r"x = `${z}$\{a}\ud800`");
    fold(r#"x = `$${"{a}\uD800"}${z}`"#, r"x = `$\{a}\ud800${z}`");
    fold(r#"x = `$${""}{a}${z}`"#, r"x = `$\{a}${z}`");
    fold(r"x = `${z}$` + `{a}${w}`", r"x = `${z}$\{a}${w}`");
    fold(r#"x = `${z}\0` + "1\uD800""#, "x = `${z}\x001\\ud800`");
    fold(r"x = `${z}\0` + `1${w}`", "x = `${z}\x001${w}`");
    fold(r#"x = `${z}\0${""}1${w}`"#, "x = `${z}\x001${w}`");
    // An escaped backslash followed by zero is not a null escape.
    fold(r#"x = `${z}\\0` + "1\uD800""#, r"x = `${z}\\01\ud800`");
    fold(r#"x = `${z}\\\0` + "1\uD800""#, "x = `${z}\\\\\x001\\ud800`");
    // Removing an unnecessary dollar escape before the join must still preserve the boundary.
    fold(r#"x = `${z}\$` + "{a}\uD800""#, r"x = `${z}$\{a}\ud800`");
}

#[test]
fn string_method_folds_handle_lone_surrogates() {
    // A lone surrogate in the receiver is one UTF-16 code unit.
    // The numeric folds count it like any other unit.
    fold(r#"x = "a\uD800b".indexOf("b")"#, "x = 2");
    fold(r#"x = "a\uD800b".indexOf("b", 2)"#, "x = 2");
    fold(r#"x = "a\uD800b".indexOf("b", 3)"#, "x = -1");
    fold(r#"x = "a\uD800b".indexOf("c")"#, "x = -1");
    // Separated lone halves never match a formed surrogate pair.
    fold(r#"x = "x\uD83Dy\uDE00z".indexOf("\u{1F600}")"#, "x = -1");
    fold(r#"x = "a\u{1F600}\uD800b".indexOf("\u{1F600}")"#, "x = 1");
    fold(r#"x = "a\uD800b\uD800b".lastIndexOf("b")"#, "x = 4");
    fold(r#"x = "a\uD800b\uD800b".lastIndexOf("b", 3)"#, "x = 2");
    fold(r#"x = "a\uD800b".lastIndexOf("")"#, "x = 3");
    fold(r#"x = "a\uD800b".charCodeAt(1)"#, "x = 55296");
    fold(r#"x = "a\uD800b".charCodeAt(2)"#, "x = 98");
    fold(r#"x = "a\uD800b".charCodeAt(3)"#, "x = NaN");
    fold(r#"x = +"\uD800""#, "x = NaN");
    // A search value with a lone surrogate matches its code unit,
    // including the same half of a formed pair.
    fold(r#"x = "a\uD800b".indexOf("\uD800")"#, "x = 1");
    fold(r#"x = "a\uD800b".lastIndexOf("\uD800")"#, "x = 1");
    fold(r#"x = "a\u{1F600}b".indexOf("\uD83D")"#, "x = 1");
    fold(r#"x = "a\u{1F600}b".indexOf("\uDE00")"#, "x = 2");
    fold(r#"x = "a\u{1F600}b".lastIndexOf("\uD83D")"#, "x = 1");
}

#[test]
fn string_folds_produce_lone_surrogates() {
    // Concatenation repairs a pair split across the operands and keeps unmatched
    // halves as lone units.
    fold(r#"x = "\uD800" + "\uDC00""#, r#"x = "\u{10000}""#);
    fold(r#"x = "a\uD83D" + "\uDE00b""#, r#"x = "a\u{1F600}b""#);
    fold(r#"x = "\uD800" + "y""#, r#"x = "\uD800y""#);
    fold(r#"x = "x" + "\uDC00""#, r#"x = "x\uDC00""#);
    // A lone surrogate is one UTF-16 code unit of the length.
    fold(r#"x = "a\uD800b".length"#, "x = 3");
    fold(r#"x = "abc\uD800".length"#, "x = 4");
    fold(r#"x = "a\u{1F600}b".length"#, "x = 4");
    // Substring folds may split a pair or slice around a lone unit.
    fold(r#"x = "a\uD800b".substring(1, 2)"#, r#"x = "\uD800""#);
    fold(r#"x = "a\uD800b".slice(1)"#, r#"x = "\uD800b""#);
    fold(r#"x = "a\u{1F600}b".charAt(1)"#, r#"x = "\uD83D""#);
    fold(r#"x = "a\u{1F600}b".charAt(2)"#, r#"x = "\uDE00""#);
    fold(r#"x = "a\uD800b".charAt(1)"#, r#"x = "\uD800""#);
    fold(r#"x = "a\uD800b".charAt(9)"#, r#"x = """#);
    // `fromCharCode` keeps surrogate units and forms adjacent pairs.
    fold("x = String.fromCharCode(55296)", r#"x = "\uD800""#);
    fold("x = String.fromCharCode(55357, 56832)", r#"x = "\u{1F600}""#);
    // Comparisons order and compare by code units.
    fold(r#"x = "\uD800" < "\uD801""#, "x = !0");
    fold(r#"x = "\uDC00" < "\uD800""#, "x = !1");
    fold(r#"x = "a\uD800" === "a\uD800""#, "x = !0");
    fold(r#"x = "\uD800" === "\uDC00""#, "x = !1");
}

#[test]
fn string_folds_decline_lone_surrogates() {
    // encodeURI and encodeURIComponent throw a URIError on a lone surrogate at runtime,
    // so folding them would change behavior.
    fold_same(r#"x = encodeURI("a\uD800")"#);
    fold_same(r#"x = encodeURIComponent("\uD800")"#);
    fold_same(r#"x = decodeURI("a\uD800")"#);
    fold_same(r#"x = decodeURIComponent("a\uD800")"#);
    // The replace and casing machinery is UTF-8 and stays unfolded.
    fold_same(r#"x = "a\uD800b".replace("a", "x")"#);
    fold_same(r#"x = "ab".replace("a", "\uD800")"#);
    fold_same(r#"x = "A\uD800".toLowerCase()"#);
}

#[test]
fn string_values_with_lone_surrogates_join_templates() {
    // A string holding a lone surrogate is inlined into a substitution or merged into a template.
    // The raw text writes the surrogate as an escape, and a template left without substitutions
    // becomes a string literal.
    fold(r#"x = `a${"\uD800"}b`"#, r#"x = "a\uD800b""#);
    fold(r#"x = `${"\uD83D"}${"\uDE00"}${a}`"#, "x = `😀${a}`");
    fold(r#"x = `p${a}` + "\uDC00""#, r"x = `p${a}\udc00`");
    fold(r#"x = "\uD83D" + `\uDE00${a}`"#, "x = `😀${a}`");
    fold(r#"x = `${"`\uD800$"}${a}`"#, r"x = `\`\ud800$${a}`");
    // `concat` joins a pair split across its arguments, as at runtime.
    fold(r#"x = "a".concat("\uD800", "\uDC00")"#, r#"x = "a\u{10000}""#);
    fold(r#"x = "\uD800".concat(a, "\uDC00")"#, r"x = `\ud800${a}\udc00`");
}

#[test]
fn test_unescape_dynamic_template_literals() {
    fold(r"`${window.foo}\u{1F680}`", "`${window.foo}🚀`");
    fold(r"`\u0061${x}\x62${y}\u{1F680}`", "`a${x}b${y}🚀`");
    fold(r"`${x}\uD83D\uDE80`", "`${x}🚀`");
    fold(r"`${x}\u0024\u007By\u007D\u0060\u005C`", r"`${x}\${y}\`\\`");
    fold(r"`${f()}\$\u0024`", "`${f()}$$`");
    // NUL is written raw, so a following digit cannot form a legacy octal escape.
    fold(r"`${x}\u000D\u0000`", "`${x}\\r\0`");
    fold(r"`${x}\u00000`", "`${x}\x000`");
    fold(r"`${x}\0${y}`", "`${x}\0${y}`");
    fold(r"`${x}\uD800\u0061\uDC00`", r"`${x}\ud800a\udc00`");
    fold_same(r"`${x}\uD800`");
    fold_same(r"`${x}\uDC00`");
    fold_same(r"String.raw`${x}\u{1F680}`");
    fold_same(r"tag`\u0061${x}\u{1F680}`");
}

#[test]
fn template_concatenation_preserves_surrogates() {
    fold(r"`${a}\uD800` + `\uDC00${b}`", "`${a}\u{10000}${b}`");
    fold(r"`${a}\uD800` + 'x'", r"`${a}\uD800x`");
    fold(r"'x' + `\uDC00${a}`", r"`x\uDC00${a}`");
    fold(r"`\uD800${'x'}\uDC00${a}`", r"`\uD800x\uDC00${a}`");
}

// Regression: when `fold_object_exp` drops or folds a spread, the dropped
// subtree must be walked through `drop_expression` so identifier references
// inside don't leak across passes. The discriminating signal is an
// otherwise-inlineable symbol that stays uninlined because a stale
// write-ref hangs around in `Scoping` (#22736).
//
// Test options keep unused declarations (`CompressOptionsUnused::Keep`), so
// `let x` survives — but with no cached write references the inline pass
// replaces `return x` with the constant value. Without the drop walk, the
// dropped subtree's stale write-ref leaves the count at 1 and inline is
// blocked.
#[test]
fn test_fold_object_spread_drop_walks_argument_refs() {
    // Path 2: spread argument is a side-effect-free function expression,
    // folded away entirely. The write to `x` inside the function body must
    // be cleared from `Scoping`, otherwise the constant inline of `x`
    // below is blocked by a stale write-reference.
    test(
        "function f() { let x = 'a'; ({...function(){ x = 'b' }}); return x; }",
        "function f() { let x = 'a'; return 'a'; }",
    );
    // Path 3: non-computed `__proto__` from an inlined object literal is
    // elided because it would set the prototype rather than become a
    // regular property. The dropped property's value subtree must be
    // walked for the same reason.
    test(
        "function f() { let x = 'a'; ({...{__proto__: function(){ x = 'b' }}}); return x; }",
        "function f() { let x = 'a'; return 'a'; }",
    );
}

mod bigint {
    use super::{
        MAX_SAFE_FLOAT, MAX_SAFE_INT, NEG_MAX_SAFE_FLOAT, NEG_MAX_SAFE_INT, fold, fold_same,
    };

    #[test]
    fn test_fold_bitwise_op_with_big_int() {
        fold("x = 1n & 1n", "x = 1n");
        fold("x = 1n & 2n", "x = 0n");
        fold("x = 3n & 1n", "x = 1n");
        fold("x = 3n & 3n", "x = 3n");

        fold("x = 1n | 1n", "x = 1n");
        fold("x = 1n | 2n", "x = 3n");
        fold("x = 1n | 3n", "x = 3n");
        fold("x = 3n | 1n", "x = 3n");
        fold("x = 3n | 3n", "x = 3n");
        fold("x = 1n | 4n", "x = 5n");

        fold("x = 1n ^ 1n", "x = 0n");
        fold("x = 1n ^ 2n", "x = 3n");
        fold("x = 3n ^ 1n", "x = 2n");
        fold("x = 3n ^ 3n", "x = 0n");

        fold("x = -1n & 0n", "x = 0n");
        fold("x = 0n & -1n", "x = 0n");
        fold("x = 1n & 4n", "x = 0n");
        fold("x = 2n & 3n", "x = 2n");

        fold("x = 1n & 3000000000n", "x = 0n");
        fold("x = 3000000000n & 1n", "x = 0n");

        // bitwise OR does not affect the sign of a bigint
        fold("x = 1n | 3000000001n", "x = 3000000001n");
        fold("x = 4294967295n | 0n", "x = 4294967295n");

        fold("x = y & 1n & 1n", "x = y & 1n");
        fold("x = y & 1n & 2n", "x = y & 0n");
        fold("x = y & 3n & 1n", "x = y & 1n");
        fold("x = 3n & y & 1n", "x = y & 1n");
        fold("x = y & 3n & 3n", "x = y & 3n");
        fold("x = 3n & y & 3n", "x = y & 3n");

        fold("x = y | 1n | 1n", "x = y | 1n");
        fold("x = y | 1n | 2n", "x = y | 3n");
        fold("x = y | 3n | 1n", "x = y | 3n");
        fold("x = 3n | y | 1n", "x = y | 3n");
        fold("x = y | 3n | 3n", "x = y | 3n");
        fold("x = 3n | y | 3n", "x = y | 3n");

        fold("x = y ^ 1n ^ 1n", "x = y ^ 0n");
        fold("x = y ^ 1n ^ 2n", "x = y ^ 3n");
        fold("x = y ^ 3n ^ 1n", "x = y ^ 2n");
        fold("x = 3n ^ y ^ 1n", "x = y ^ 2n");
        fold("x = y ^ 3n ^ 3n", "x = y ^ 0n");
        fold("x = 3n ^ y ^ 3n", "x = y ^ 0n");

        // TypeError: Cannot mix BigInt and other types
        fold_same("1n & 1");
        fold_same("1n | 1");
        fold_same("1n ^ 1");
    }

    #[test]
    fn test_bigint_number_comparison() {
        fold("1n < 2", "!0");
        fold("1n > 2", "!1");
        fold("1n == 1", "!0");
        fold("1n == 2", "!1");
        // one side is not converted to a BigInt, so the result is unknown
        fold_same("1e21 == 1000000000000000000000n");
        fold_same("2n ** 3n == 8");

        // comparing with decimals is allowed
        fold("1n < 1.1", "!0");
        fold("1n < 1.9", "!0");
        fold("1n < 0.9", "!1");
        fold("-1n < -1.1", "!1");
        fold("-1n < -1.9", "!1");
        fold("-1n < -0.9", "!0");
        fold("1n > 1.1", "!1");
        fold("1n > 0.9", "!0");
        fold("-1n > -1.1", "!0");
        fold("-1n > -0.9", "!1");

        // Don't fold unsafely large numbers because there might be floating-point error
        fold(&format!("0n > {MAX_SAFE_INT}"), "!1");
        fold(&format!("0n < {MAX_SAFE_INT}"), "!0");
        fold(&format!("0n > {NEG_MAX_SAFE_INT}"), "!0");
        fold(&format!("0n < {NEG_MAX_SAFE_INT}"), "!1");
        fold(&format!("0n > {MAX_SAFE_FLOAT}"), "!1");
        fold(&format!("0n < {MAX_SAFE_FLOAT}"), "!0");
        fold(&format!("0n > {NEG_MAX_SAFE_FLOAT}"), "!0");
        fold(&format!("0n < {NEG_MAX_SAFE_FLOAT}"), "!1");

        // comparing with Infinity is allowed
        fold("1n < Infinity", "!0");
        fold("1n > Infinity", "!1");
        fold("1n < -Infinity", "!1");
        fold("1n > -Infinity", "!0");

        // null is interpreted as 0 when comparing with bigint
        fold("1n < null", "!1");
        fold("1n > null", "!0");
    }

    #[test]
    fn test_bigint_string_comparison() {
        fold("1n < '2'", "!0");
        fold("2n > '1'", "!0");
        fold("123n > '34'", "!0");
        fold("1n == '1'", "!0");
        fold("1n == '2'", "!1");
        fold("1n != '1'", "!1");
        fold("1n === '1'", "!1");
        fold("1n !== '1'", "!0");
    }

    #[test]
    fn test_string_bigint_comparison() {
        fold("'1' < 2n", "!0");
        fold("'2' > 1n", "!0");
        fold("'123' > 34n", "!0");
        fold("'1' == 1n", "!0");
        fold("'1' == 2n", "!1");
        fold("'1' != 1n", "!1");
        fold("'1' === 1n", "!1");
        fold("'1' !== 1n", "!0");

        // `StringToBigInt`: `StrWhiteSpace` around the literal, leading zeros allowed
        fold("'012' == 12n", "!0");
        fold("' 1 ' == 1n", "!0");
        fold("'\\u000b1' == 1n", "!0");
        fold("'\\u{FEFF}1' == 1n", "!0");
        // not a `StringIntegerLiteral` (U+0085 is not `StrWhiteSpace`, no numeric separators)
        fold_same("'\\u00851' == 1n");
        fold_same("'1_0' == 10n");
        fold_same("'0x1_0' == 16n");
    }

    #[test]
    fn test_object_bigint_comparison() {
        fold_same("{ valueOf: function() { return 0n; } } != 0n");
        fold_same("{ toString: function() { return '0'; } } != 0n");
    }

    #[test]
    fn test_fold_object_spread() {
        fold_same("({ z, ...a })");
        let result = "({ z })";
        fold("({ z, ...[] })", result);
        fold("({ z, ...{} })", result);
        fold("({ z, ...undefined })", result);
        fold("({ z, ...void 0 })", result);
        fold("({ z, ...null })", result);
        fold("({ z, ...true })", result);
        fold("({ z, ...!0 })", result);
        fold("({ z, ...!1 })", result);
        fold("({ z, ...1 })", result);
        fold("({ z, ...1n })", result);
        fold("({ z, .../asdf/ })", result);
        fold("({ z, ...()=>{} })", result);
        fold("({ z, ...function(){} })", result);
        fold_same("({ z, ...'abc' })");
        fold("({ a: 0, ...{ b: 1 } })", "({ a: 0, b: 1 })");
        fold("({ a: 0, ...{ b: 1, ...{ c: 2 } } })", "({ a: 0, b: 1, c: 2 })");
        fold("({ a: 0, ...{ a: 1 } })", "({ a: 0, a: 1 })"); // can be fold to `({ a: 1 })`
        fold("({ a: foo(), ...{ a: bar() } })", "({ a: foo(), a: bar() })"); // can be fold to `({ a: (foo(), bar()) })`
        fold_same("({ ...{ get a() { return 0 } } })");
        fold("({ ...{ __proto__: null } })", "({})");
        fold("({ ...{ '__proto__': null } })", "({})");
        fold_same("({ a: foo(), ...{ __proto__: bar() }, b: baz() })"); // can be folded to `({ a: foo(), b: (bar(), baz()) })`
        fold("({ ...{ __proto__() {} } })", "({ __proto__() {} })");
        fold("({ ...{ ['__proto__']: null } })", "({ ['__proto__']: null })");

        // A method's `super` is bound to the object literal it was defined in, so a method that
        // uses `super` can't be moved into the outer object.
        fold_same("({ __proto__: a, ...{ __proto__: b, m() { return super.x } } })");
        fold_same("({ ...{ m() { return super.x } } })");
        fold_same("({ ...{ m() { super.x = 1 } } })");
        fold_same("({ ...{ m(a = super.x) {} } })");
        fold_same("({ ...{ m() { return () => super.x } } })");
        fold_same("({ a: 0, ...{ b: 1, m() { return super.x } } })");
        // Computed keys are evaluated in the enclosing method, so they see its `super`.
        fold_same("({ ...{ m() { return { [super.x]() {} } } } })");
        fold_same("({ ...{ m() { return class { [super.x] = 1 } } } })");
        // Nested methods and class fields have their own `super`, so the outer method still folds.
        fold(
            "({ __proto__: a, ...{ m() { return { __proto__: b, n() { return super.x } } } } })",
            "({ __proto__: a, m() { return { __proto__: b, n() { return super.x } } } })",
        );
        fold(
            "({ ...{ m() { return class extends A { x = super.x } } } })",
            "({ m() { return class extends A { x = super.x } } })",
        );
        // Methods without `super` still fold.
        fold("({ ...{ m() { return this.x } } })", "({ m() { return this.x } })");
        fold("({ a: 0, ...{ m() {}, b: 1 } })", "({ a: 0, m() {}, b: 1 })");
    }
}

/// Rotating `(k1 op x) op right` into `x op (k1 op right)` drops `k1` and
/// `right`, so it is only sound when neither has side effects. `[expr].length`
/// evaluates to a constant while still running `expr`.
#[test]
fn test_fold_left_child_op_keeps_side_effects() {
    fold_same("(3 ^ x) ^ [(y = 9), 1].length");
    fold_same("(x ^ 3) ^ [(y = 9), 1].length");
    fold_same("(3 | x) | [(y = 9), 1].length");
    fold_same("(3 & x) & [(y = 9), 1].length");
    fold_same("(3 ^ [(y = 9), 1].length) ^ x");
    fold_same("([(y = 9), 1].length ^ x) ^ 3");
    fold_same("(x ^ [(y = 9), 1].length) ^ 3");
    // Still folds when nothing has side effects.
    fold("(3 ^ x) ^ [1, 1].length", "x ^ 1");
}

#[test]
fn test_fold_int32_add_sub() {
    test_smallest(
        "const SIZE = 4; const SIZE_SHIFT = 2; const START_OFFSET = 0; const TYPE_OFFSET = 1; export let start = buffer[(index << SIZE_SHIFT) + START_OFFSET]; export let previousType = buffer[(index << SIZE_SHIFT) - SIZE + TYPE_OFFSET];",
        "export let start = buffer[index << 2]; export let previousType = buffer[(index << 2) - 3];",
    );

    fold("(a << 2) + 0", "a << 2");
    fold("0 + (a << 2)", "a << 2");
    fold("(a << 2) - 0", "a << 2");
    fold("(a >>> b) + 0", "a >>> b");
    fold("(~+a) + 0", "~+a");
    fold("(a << 2) + -0", "a << 2");
    fold("(f() << 2) + 0", "f() << 2");

    fold("(a << 2) - 4 + 1", "(a << 2) - 3");
    fold("(a << 2) + 4 - 1", "(a << 2) + 3");
    fold("(a << 2) + 4 + 1", "(a << 2) + 5");
    fold("(a << 2) - 4 - 1", "(a << 2) - 5");
    fold("(a << 2) - 1 + 4", "(a << 2) + 3");
    fold("(a << 2) - 4 + 4", "a << 2");
    fold("(a << 2) - 4 + 1 + 2", "(a << 2) - 1");
    fold("(a << 2) + 9007194959773696 - 1", "(a << 2) + 9007194959773695");
    fold("(a << 2) + 1e9 - 1e9", "a << 2");
    fold("(1e9 - 4) + 1", "1e9 - 3");
    fold("(1e9 + 4) + 1", "1e9 + 5");
    fold("(1e9 + 1) + 0", "1e9 + 1");
    fold("(1e9 + 4) - 1", "1e9 + 3");

    fold_same("0 - (a << 2)");
    fold_same("(a << b) + 0");
    fold_same("(a << b) - 4 + 1");
    fold_same("~a + 0");
    fold_same("a + 0");
    fold_same("(a * 2 - 5) + 1");
    fold_same("(a << 2) - 4.5 + 1");
    fold_same("(a ? -0 : b << 2) + 0");
    fold_same("(a << 2) + 9007194959773697 - 1");
    fold_same("(a << 2) + 9007194959773696 + 1");
    fold_same("(a << 2) - 1e9 - 1");
    fold_same("(a << 2) + 0n");
    fold_same("(a << 2) + NaN - NaN");
}

#[test]
fn test_fold_numeric_identity() {
    // `n - 0`, `n * 1` and `n / 1` are `n` for every number, including `-0` and `NaN`.
    fold("(a << 2) * 1", "a << 2");
    fold("1 * (a << 2)", "a << 2");
    fold("(a << 2) / 1", "a << 2");
    fold("(a * 2) - 0", "a * 2");
    fold("(a * 2) * 1", "a * 2");
    fold("(+a) - 0", "+a");
    fold("2 ** a - 0", "2 ** a");
    // Otherwise they are all `ToNumber(A)`, which `+A` does in fewer bytes.
    fold("a - 0", "+a");
    fold("a * 1", "+a");
    fold("1 * a", "+a");
    fold("a / 1", "+a");
    fold("a.b - 0", "+a.b");
    fold("f() * 1", "+f()");
    fold("-a - 0", "+-a");
    fold("typeof a - 0", "+typeof a");
    fold("[a] - 0", "+[a]");
    fold("`${a}` - 0", "+`${a}`");
    fold("new A - 0", "+new A()");
    fold("a?.b * 1", "+a?.b");
    fold("tag`x` / 1", "+tag`x`");
    fold("a++ - 0", "+a++");
    // `+A` would need parentheses, or a space in `+ ++a`.
    fold_same("a * b - 0");
    fold_same("(a ? 1 : b) - 0");
    fold_same("++a - 0");
    fold("--a - 0", "+--a");
    // Right after another `+`, `+A` needs a space (`a+ +b`), so it only saves bytes where the
    // original needed parentheses.
    fold_same("x = 0 * a + 1 * b + 1 * c");
    fold_same("x = a + 1 * b * c");
    fold_same("x = a + (b * 1) % c");
    fold("x = 'a' + (a - 0)", "x = 'a' + +a");
    fold("x = a + (b - 0) / c", "x = a + +b / c");
    fold("x = +(a * 1)", "x = + +a");
    fold("(a * 1 - 5) + 1", "a - 5 + 1");
    fold("x = 1 * a + 0 * b", "x = +a + 0 * b");
    fold("x = c - 1 * a", "x = c - +a");
    // Shorter when the enclosing operation folds away too.
    fold("x = a + (1 * b - 0)", "x = a + +b");
    // `delete A` would delete the reference `A`; `delete (Math.PI * 1)` is `true`.
    fold("x = delete (Math.PI * 1)", "x = !0");
    fold("x = delete (Number.MAX_VALUE - 0)", "x = !0");
    // `n - -0` is `+0` for `n === -0`, and `+` may concatenate.
    fold_same("a - -0");
    fold_same("(a * 2) - -0");
    fold_same("a + 0");
    fold_same("(a * 2) + 0");
    // Not the identity element.
    fold_same("a * -1");
    fold_same("1 / a");
    fold_same("0 - a");
    // `BigInt` operands throw; leave them alone.
    fold_same("1n - 0");
    fold_same("a.b * 1n");
    // Operands that evaluate fold to their value first, rather than becoming `+A`.
    fold("x = void 0 - 0", "x = NaN");
    fold("x = '3' * 1", "x = 3");
    fold("x = null / 1", "x = 0");
}
