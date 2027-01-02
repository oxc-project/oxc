use oxc_span::SourceType;

use crate::{
    CompressOptions, CompressOptionsKeepNames, CompressOptionsUnused, default_options, test,
    test_options, test_same, test_same_options, test_same_options_source_type, test_same_smallest,
    test_smallest, test_target_same,
};

#[test]
fn test_fold_return_result() {
    test("function f(){return !1;}", "function f(){return !1}");
    test("function f(){return null;}", "function f(){return null}");
    test("function f(){return void 0;}", "function f(){}");
    test("function f(){return void foo();}", "function f(){foo()}");
    test("function f(){return undefined;}", "function f(){}");
    test("function f(){return a,void 0;}", "function f(){a;}");
    test("function f(){b;return a,void 0;}", "function f(){b,a;}");
    test("function f(){b,c;return a,void 0;}", "function f(){b,c,a;}");
    test("function f(){if(a()){return undefined;}}", "function f(){a()}");
    test_same("function a(undefined) { return undefined; }");
    test_same("function f(){return foo()}");

    // `return undefined` has a different semantic in async generator function.
    test("function foo() { return undefined }", "function foo() { }");
    test("function* foo() { return undefined }", "function* foo() { }");
    test("async function foo() { return undefined }", "async function foo() { }");
    test_same("async function* foo() { return void 0 }");
    test_same("class Foo { async * foo() { return void 0 } }");
    test(
        "async function* foo() { function bar () { return void 0 } return bar }",
        "async function* foo() { return function() {}; }",
    );
    test(
        "async function* foo() { let bar = () => { return void 0 }; return bar }",
        "async function* foo() { return () => {} }",
    );
}

#[test]
fn test_undefined() {
    test("let x = undefined", "let x");
    test("const x = undefined", "const x = void 0");
    test("var x = undefined", "var x = void 0");
    test_same("var undefined = 1;function f() {var undefined=2,x;}");
    test_same("function f(undefined) {}");
    test_same("try { foo } catch(undefined) {foo(undefined)}");
    test("for (undefined in {}) {}", "for(undefined in {});");
    test("undefined++;", "undefined++");
    test("undefined += undefined;", "undefined+=void 0");
    // shadowed: a parameter named `undefined` must not be substituted with `void 0`.
    test_same("use((function(undefined) { return typeof undefined; })(value))");
    test("(function(undefined) { foo(typeof undefined); })()", "foo('undefined')");
    // destructuring throw error side effect
    test_same("var {} = void 0");
    test_same("var [] = void 0");
    // `delete undefined` returns `false`
    // `delete void 0` returns `true`
    test("delete undefined", "");
}

#[test]
fn test_fold_true_false_comparison() {
    test("v = x == true", "v = x == 1");
    test("v = x == false", "v = x == 0");
    test("v = x != true", "v = x != 1");
    test("v = x < true", "v = x < !0");
    test("v = x <= true", "v = x <= !0");
    test("v = x > true", "v = x > !0");
    test("v = x >= true", "v = x >= !0");

    test("v = x instanceof true", "v = x instanceof !0");
    test("v = x + false", "v = x + !1");

    // Order: should perform the nearest.
    test("v = x == x instanceof false", "v = x == x instanceof !1");
    test("v = x in x >> true", "v = x in x >> !0");
    test("v = x == fake(false)", "v = x == fake(!1)");

    // The following should not be folded.
    test("v = x === true", "v = x === !0");
    test("v = x !== false", "v = x !== !1");
}

/// Based on https://github.com/terser/terser/blob/58ba5c163fa1684f2a63c7bc19b7ebcf85b74f73/test/compress/assignment.js
#[test]
fn test_fold_normal_assignment_to_combined_assignment() {
    test("x = x + 3", "x += 3");
    test("x = x - 3", "x -= 3");
    test("x = x / 3", "x /= 3");
    test("x = x * 3", "x *= 3");
    test("x = x >> 3", "x >>= 3");
    test("x = x << 3", "x <<= 3");
    test("x = x >>> 3", "x >>>= 3");
    test("x = x | 3", "x |= 3");
    test("x = x ^ 3", "x ^= 3");
    test("x = x % 3", "x %= 3");
    test("x = x & 3", "x &= 3");
    test("x = x + g()", "x += g()");
    test("x = x - g()", "x -= g()");
    test("x = x / g()", "x /= g()");
    test("x = x * g()", "x *= g()");
    test("x = x >> g()", "x >>= g()");
    test("x = x << g()", "x <<= g()");
    test("x = x >>> g()", "x >>>= g()");
    test("x = x | g()", "x |= g()");
    test("x = x ^ g()", "x ^= g()");
    test("x = x % g()", "x %= g()");
    test("x = x & g()", "x &= g()");

    test_same("x = 3 + x");
    test_same("x = 3 - x");
    test_same("x = 3 / x");
    test_same("x = 3 * x");
    test_same("x = 3 >> x");
    test_same("x = 3 << x");
    test_same("x = 3 >>> x");
    test_same("x = 3 | x");
    test_same("x = 3 ^ x");
    test_same("x = 3 % x");
    test_same("x = 3 & x");
    test_same("x = g() + x");
    test_same("x = g() - x");
    test_same("x = g() / x");
    test_same("x = g() * x");
    test_same("x = g() >> x");
    test_same("x = g() << x");
    test_same("x = g() >>> x");
    test_same("x = g() | x");
    test_same("x = g() ^ x");
    test_same("x = g() % x");
    test_same("x = g() & x");

    test_same("x = (x -= 2) ^ x");

    // GetValue(x) has no sideeffect when x is a resolved identifier
    test("var x; x.y = x.y + 3", "var x; x.y += 3");
    test("var x; x.#y = x.#y + 3", "var x; x.#y += 3");
    test_same("x.y = x.y + 3");
    // this can be compressed if `y` does not have side effect
    test_same("var x; x[y] = x[y] + 3");
    // GetValue(x) has a side effect in this case
    // Example case: `var a = { get b() { console.log('b'); return { get c() { console.log('c') } } } }; a.b.c = a.b.c + 1`
    test_same("var x; x.y.z = x.y.z + 3");
    // This case is not supported, since the minifier does not support with statements
    // test_same("var x; with (z) { x.y || (x.y = 3) }");
}

#[test]
fn test_fold_subtraction_assignment() {
    test("x -= 1", "--x");
    test("x -= -1", "++x");
    test_same("x -= 2");
    test_same("x += 1"); // The string concatenation may be triggered, so we don't fold this.
    test_same("x += -1");
}

#[test]
fn test_fold_literal_object_constructors() {
    test("x = new Object", "x = ({})");
    test("x = new Object()", "x = ({})");
    test("x = Object()", "x = ({})");
    test("x = Object(null)", "x = {}");
    test("x = Object(undefined)", "x = {}");
    test("x = new Object(void 0)", "x = {}");
    test("x = new window.Object(null)", "x = {}");
    test_same("function f(undefined) { return Object(undefined) }");
    test_same("function f(Object) { return Object(null) }");
    test_same("x = Object(void effect())");

    test(
        "x = (function (){function Object(){this.x=4}return new Object();})();",
        "x = new function() { this.x = 4; }();",
    );

    test("x = new window.Object", "x = ({})");
    test("x = new window.Object()", "x = ({})");

    // Mustn't fold optional chains
    test("x = window.Object()", "x = ({})");
    test("x = window.Object?.()", "x = Object?.()");
    test_same("function f(window) { return new window.Object(); }");
    test_same("function f(window) { return window.Array(); }");
    test_same("function f(window) { return window.Object?.(); }");
    test_same("function f(Object) { return window.Object?.(); }");

    test(
        "x = (function (){function Object(){this.x=4};return new window.Object;})();",
        "x = (function (){function Object(){this.x=4}return {};})();",
    );
}

#[test]
fn test_fold_literal_array_constructors() {
    test("x = new Array", "x = []");
    test("x = new Array()", "x = []");
    test("x = Array()", "x = []");
    // do not fold optional chains
    test_same("x = Array?.()");

    // One argument
    test("x = new Array(0)", "x = []");
    test("x = new Array(\"a\")", "x = [\"a\"]");
    test("x = new Array(1)", "x = [,]");
    test("x = new Array(6)", "x = [,,,,,,]");
    test("x = new Array(7)", "x = Array(7)");
    test("x = new Array(7n)", "x = [7n]");
    test("x = new Array(y)", "x = Array(y)");
    test("x = new Array(foo())", "x = Array(foo())");
    test_same("x = new Array(...y)");
    test("x = new Array(...[3])", "x = [,,,]");
    test("x = Array(0)", "x = []");
    test("x = Array(\"a\")", "x = [\"a\"]");
    test_same("x = Array(7)");
    test_same("x = Array(y)");
    test_same("x = Array(foo())");
    test_same("x = Array(...y)");
    test("x = Array(...[3])", "x = [,,,]");

    // 1+ arguments
    test("x = new Array(1, 2, 3, 4)", "x = [1, 2, 3, 4]");
    test("x = Array(1, 2, 3, 4)", "x = [1, 2, 3, 4]");
    test_same("x = new Array(foo, ...bar)");
    test_same("x = Array(foo, ...bar)");
    test_same("x = new Array(...foo, bar)");
    test_same("x = Array(...foo, bar)");
    test("x = new Array(foo, bar, ...baz)", "x = [foo, bar, ...baz]");
    test("x = Array(foo, bar, ...baz)", "x = [foo, bar, ...baz]");
    test("x = new Array(foo, ...bar, baz)", "x = [foo, ...bar, baz]");
    test("x = Array(foo, ...bar, baz)", "x = [foo, ...bar, baz]");
    test("x = new Array(...foo, bar, baz)", "x = [...foo, bar, baz]");
    test("x = Array(...foo, bar, baz)", "x = [...foo, bar, baz]");
    test("x = new Array(3, ...[])", "x = [,,,]");
    test("x = Array(3, ...[])", "x = [,,,]");
    test("x = new Array('a', 1, 2, 'bc', 3, {}, 'abc')", "x = ['a', 1, 2, 'bc', 3, {}, 'abc']");
    test("x = Array('a', 1, 2, 'bc', 3, {}, 'abc')", "x = ['a', 1, 2, 'bc', 3, {}, 'abc']");
    test("x = new Array(Array(1, '2', 3, '4'))", "x = [[1, '2', 3, '4']]");
    test("x = Array(Array(1, '2', 3, '4'))", "x = [[1, '2', 3, '4']]");
    test(
        "x = new Array(Object(), Array(\"abc\", Object(), Array(Array())))",
        "x = [{}, [\"abc\", {}, [[]]]]",
    );
    test(
        "x = new Array(Object(), Array(\"abc\", Object(), Array(Array())))",
        "x = [{}, [\"abc\", {}, [[]]]]",
    );
}

#[test]
fn test_fold_new_expressions() {
    test("let _ = new Error()", "let _ = /* @__PURE__ */ Error()");
    test("let _ = new Error('a')", "let _ = /* @__PURE__ */ Error('a')");
    test("let _ = new Error('a', { cause: b })", "let _ = Error('a', { cause: b })");
    test_same("var Error; new Error()");
    test("let _ = new EvalError()", "let _ = /* @__PURE__ */ EvalError()");
    test("let _ = new RangeError()", "let _ = /* @__PURE__ */ RangeError()");
    test("let _ = new ReferenceError()", "let _ = /* @__PURE__ */ ReferenceError()");
    test("let _ = new SyntaxError()", "let _ = /* @__PURE__ */ SyntaxError()");
    test("let _ = new TypeError()", "let _ = /* @__PURE__ */ TypeError()");
    test("let _ = new URIError()", "let _ = /* @__PURE__ */ URIError()");
    test("let _ = new AggregateError('a')", "let _ = /* @__PURE__ */ AggregateError('a')");

    test("new Function()", "Function()");
    test("new Function('a', 'b', 'console.log(a, b)')", "Function('a', 'b', 'console.log(a, b)')");
    test_same("var Function; new Function()");

    // RegExp is validated using the regex parser to determine if it's pure.
    // Valid patterns can be removed, invalid patterns must be kept.
    // https://github.com/oxc-project/oxc/issues/18050
    test("new RegExp()", ""); // Valid: empty pattern
    test("new RegExp('a')", ""); // Valid: simple pattern
    test("new RegExp(0)", "RegExp(0)"); // Can't validate non-string literal
    test("new RegExp(null)", "RegExp(null)"); // Can't validate non-string literal
    test("x = new RegExp('a', 'g')", "x = /* @__PURE__ */ RegExp('a', 'g')"); // Valid pattern, marked as pure
    test_same("new RegExp(foo)"); // Can't validate variable
    // RegExp literal is always valid
    test("new RegExp(/foo/)", "");
    // Invalid patterns and flags must not be removed (they throw SyntaxError at runtime)
    test_same("RegExp('[')");
    test_same("RegExp('a', 'xyz')");
}

#[test]
fn test_compress_typed_array_constructor() {
    // `new Int8Array(0)` is equivalent to `new Int8Array()`: the `0` arg is folded
    // away and the pure empty construction is dropped when its result is unused.
    test("new Int8Array(0)", "");
    test("new Uint8Array(0)", "");
    test("new Uint8ClampedArray(0)", "");
    test("new Int16Array(0)", "");
    test("new Uint16Array(0)", "");
    test("new Int32Array(0)", "");
    test("new Uint32Array(0)", "");
    test("new Float32Array(0)", "");
    test("new Float64Array(0)", "");
    test("new BigInt64Array(0)", "");
    test("new BigUint64Array(0)", "");
    test("new Int8Array()", "");
    // A numeric-literal length is pure (or a droppable max-length RangeError).
    test("new Int8Array(8)", "");

    // Not optimized when shadowed, or with a negative / non-literal / extra length.
    test_same("var Int8Array; new Int8Array(0)");
    test_same("new Int8Array(-1)");
    test_same("new Int8Array(a)");
    test_same("new Int8Array(0, a)");
}

#[test]
fn test_string_array_splitting() {
    const REPEAT: usize = 20;
    let additional_args = ",'1'".repeat(REPEAT);
    let test_with_longer_args =
        |source_text_partial: &str, expected_partial: &str, delimiter: &str| {
            let expected = &format!(
                "var x=/* @__PURE__ */'{expected_partial}{}'.split('{delimiter}')",
                format!("{delimiter}1").repeat(REPEAT)
            );
            test(&format!("var x=[{source_text_partial}{additional_args}]"), expected);
        };
    let test_same_with_longer_args = |source_text_partial: &str| {
        test_same(&format!("var x=[{source_text_partial}{additional_args}]"));
    };

    test_same_with_longer_args("'1','2','3','4'");
    test_same_with_longer_args("'1','2','3','4','5'");
    test_same_with_longer_args("`1${a}`,'2','3','4','5','6'");
    test_with_longer_args("'1','2','3','4','5','6'", "123456", "");
    test_with_longer_args("'1','2','3','4','5','00'", "1.2.3.4.5.00", ".");
    test_with_longer_args("'1','2','3','4','5','6','7'", "1234567", "");
    test_with_longer_args("'1','2','3','4','5','6','00'", "1.2.3.4.5.6.00", ".");
    test_with_longer_args("'.,',',',',',',',',',','", ".,(,(,(,(,(,", "(");
    test_with_longer_args("',,','.',',',',',',',','", ",,(.(,(,(,(,", "(");
    test_with_longer_args("'a,','.',',',',',',',','", "a,(.(,(,(,(,", "(");
    test_with_longer_args("`1`,'2','3','4','5','6'", "123456", "");

    // all possible delimiters used, leave it alone
    test_same_with_longer_args("'.', ',', '(', ')', ' '");

    test_options(
        &format!("var x=['1','2','3','4','5','6'{additional_args}]"),
        "",
        &CompressOptions { unused: CompressOptionsUnused::Remove, ..default_options() },
    );
}

#[test]
fn test_template_string_to_string() {
    test("x = `abcde`", "x = 'abcde'");
    // A lone surrogate in the cooked value is kept as the same code unit.
    test("x = `\\ud800y`", "x = '\\ud800y'");
    test("x = `${'\\ud800'}`", "x = '\\ud800'");
    test("x = `${'\\ud800'}`.length", "x = 1");
    test("x = `\\ud83d${'\\ude00'}`", "x = '\u{1F600}'");
    test("x = `ab cd ef`", "x = 'ab cd ef'");
    test_same("x = `hello ${name}`");
    test_same("tag `hello ${name}`");
    test_same("tag `hello`");
    test("x = `hello ${'foo'}`", "x = 'hello foo'");
    test("x = `${2} bananas`", "x = '2 bananas'");
    test("x = `This is ${true}`", "x = 'This is true'");
    test_same("x = `a${void f()}b`");
}

#[test]
#[ignore = "Calling a bound function without a receiver is not simplified to a direct call"]
fn test_bind_without_receiver() {
    test("((function(){}).bind())()", "((function(){}))()");
    test("((function(){}).bind())(a)", "((function(){}))(a)");
}

#[test]
fn test_bind_to_call() {
    test("((function(){}).bind(a))()", "((function(){})).call(a)");
    test("((function(){}).bind(a,b))()", "((function(){})).call(a,b)");
    test("((function(){}).bind(a))(b)", "((function(){})).call(a,b)");
    test("((function(){}).bind(a,b))(c)", "((function(){})).call(a,b,c)");

    // Without using type information we don't know "f" is a function.
    test_same("(f.bind())()");
    test_same("(f.bind(a))()");
    test_same("(f.bind())(a)");
    test_same("(f.bind(a))(b)");
}

#[test]
fn test_rotate_string_addition() {
    test(
        "function f(a, b) { return typeof a + ('in ' + b) }",
        "function f(a, b) { return typeof a + 'in ' + b }",
    );
    test(
        "function f(a, b) { return typeof a() + ('in ' + b()) }",
        "function f(a, b) { return typeof a() + 'in ' + b() }",
    );
    test(
        "function f(a, b) { return a + ' is ' + ('in ' + b) }",
        "function f(a, b) { return a + ' is in ' + b }",
    );

    test_same("function f(a, b) { return a + ('in ' + b) }");
    test_same("function f(b) { return { valueOf() { return sideEffect() } } + ('in ' + b()) }");
    test_same("function f(a, b) { return typeof a + (1 + b) }");
    test_same("function f(b) { return 1e20 + ('in ' + b) }");
}

#[test]
fn test_rotate_associative_operators() {
    test(
        "function f(a, b, c) { return a || (b || c) }",
        "function f(a, b, c) { return (a || b) || c }",
    );
    test(
        "function f(a, b, c) { return a && (b && c) }",
        "function f(a, b, c) { return (a && b) && c }",
    );
    test(
        "function f(a, b, c) { return a ?? (b ?? c) }",
        "function f(a, b, c) { return (a ?? b) ?? c }",
    );

    test(
        "function f(a, b, c) { return a | (b | c) }",
        "function f(a, b, c) { return (a | b) | c }",
    );
    test(
        "function f(a, b, c) { return a() | (b | c) }",
        "function f(a, b, c) { return (a() | b) | c }",
    );
    test(
        "function f(a, b, c) { return a | (b() | c) }",
        "function f(a, b, c) { return (a | b()) | c }",
    );
    // c() will not be executed when `a | b` throws an error
    test_same("function f(a, b, c) { return a | (b | c()) }");
    test(
        "function f(a, b, c) { return a & (b & c) }",
        "function f(a, b, c) { return (a & b) & c }",
    );
    test(
        "function f(a, b, c) { return a ^ (b ^ c) }",
        "function f(a, b, c) { return (a ^ b) ^ c }",
    );

    // avoid rotation to prevent precision loss
    // also multiplication is not associative due to floating point precision
    // https://tc39.es/ecma262/multipage/ecmascript-data-types-and-values.html#sec-numeric-types-number-multiply
    test_same("function f(a, b, c) { return a + (b + c) }");
    test_same("function f(a, b, c) { return a - (b - c) }");
    test_same("function f(a, b, c) { return a / (b / c) }");
    test_same("function f(a, b, c) { return a % (b % c) }");
    test_same("function f(a, b, c) { return a ** (b ** c) }");

    test("function f(a, b, c) { return a * (b % c) }", "function f(a, b, c) { return b % c * a }");
    test_same("function f(a, b, c) { return a() * (b % c) }"); // a may update b / c
    test_same("function f(a, b, c) { return a * (b() % c) }"); // b may update b / c
    test_same("function f(a, b, c) { return a * (b % c()) }"); // c may update b / c
    test("function f(a, b, c) { return a * (b / c) }", "function f(a, b, c) { return b / c * a }");
    test("function f(a, b, c) { return a * (b * c) }", "function f(a, b, c) { return b * c * a }");

    test_same("function f(a, b, c, d) { return a * b * (c / d) }");
    test_same("function f(a, b, c, d) { return (a + b) * (c % d) }");
    // Don't swap if left has division (already high precedence)
    test_same("function f(a, b, c, d) { return a / b * (c % d) }");
}

#[test]
fn nullish_coalesce() {
    test("a ?? (b ?? c);", "(a ?? b) ?? c");
}

#[test]
fn test_fold_arrow_function_return() {
    test("const foo = () => void 0", "const foo = () => {}");
    test("const foo = () => undefined", "const foo = () => {}");
    test("const foo = value => void log(value)", "const foo = value => { log(value) }");
    test("const foo = () => void (a(), b())", "const foo = () => { a(), b() }");
    test("const foo = async () => void await f()", "const foo = async () => { await f() }");
    test_same("const foo = undefined => undefined");
    test("const foo = () => { return 'baz' }", "const foo = () => 'baz'");
    test("const foo = () => { foo.foo; return 'baz' }", "const foo = () => (foo.foo, 'baz')");
}

#[test]
fn test_fold_is_typeof_equals_undefined_resolved() {
    test(
        "v = function(x) { return typeof x !== 'undefined' }",
        "v = function(x) { return x !== void 0 }",
    );
    test(
        "v = function(x) { return typeof x != 'undefined' }",
        "v = function(x) { return x !== void 0 }",
    );
    test(
        "v = function(x) { return 'undefined' !== typeof x }",
        "v = function(x) { return x !== void 0 }",
    );
    test(
        "v = function(x) { return 'undefined' != typeof x }",
        "v = function(x) { return x !== void 0 }",
    );

    test(
        "v = function(x) { return typeof x === 'undefined' }",
        "v = function(x) { return x === void 0 }",
    );
    test(
        "v = function(x) { return typeof x == 'undefined' }",
        "v = function(x) { return x === void 0 }",
    );
    test(
        "v = function(x) { return 'undefined' === typeof x }",
        "v = function(x) { return x === void 0 }",
    );
    test(
        "v = function(x) { return 'undefined' == typeof x }",
        "v = function(x) { return x === void 0 }",
    );

    test(
        "v = function(x) { return function() { return typeof x !== 'undefined' } }",
        "v = function(x) { return function() { return x !== void 0 } }",
    );
    test(
        "v = typeof x !== 'undefined'; function foo() { var x }",
        "v = typeof x < 'u'; function foo() { var x }",
    );
    test("v = typeof x !== 'undefined'; { var x }", "v = x !== void 0; var x;");
    test("v = typeof x !== 'undefined'; { let x }", "v = typeof x < 'u'; { let x }");
    test("v = typeof x !== 'undefined'; var x", "v = x !== void 0; var x");
    // input and output both errors with same TDZ error
    test("v = typeof x !== 'undefined'; let x", "v = x !== void 0; let x");

    test("v = typeof x.y === 'undefined'", "v = x.y === void 0");
    test("v = typeof x.y !== 'undefined'", "v = x.y !== void 0");
    test("v = typeof (x + '') === 'undefined'", "v = x + '' === void 0");

    test("var x; v = typeof x !== 'undefined'", "var x; v = !1");
    test("var x; v = typeof x === 'undefined'", "var x; v = !0");
}

/// Port from <https://github.com/evanw/esbuild/blob/v0.24.2/internal/js_parser/js_parser_test.go#L4658>
#[test]
fn test_fold_is_typeof_equals_undefined() {
    test("v = typeof x !== 'undefined'", "v = typeof x < 'u'");
    test("v = typeof x != 'undefined'", "v = typeof x < 'u'");
    test("v = 'undefined' !== typeof x", "v = typeof x < 'u'");
    test("v = 'undefined' != typeof x", "v = typeof x < 'u'");

    test("v = typeof x === 'undefined'", "v = typeof x > 'u'");
    test("v = typeof x == 'undefined'", "v = typeof x > 'u'");
    test("v = 'undefined' === typeof x", "v = typeof x > 'u'");
    test("v = 'undefined' == typeof x", "v = typeof x > 'u'");
}

#[test]
fn test_fold_is_object_and_not_null() {
    test(
        "v = function(foo) { return typeof foo === 'object' && foo !== null }",
        "v = function(foo) { return typeof foo == 'object' && !!foo }",
    );
    test(
        "v = function(foo) { return typeof foo == 'object' && foo !== null }",
        "v = function(foo) { return typeof foo == 'object' && !!foo }",
    );
    test(
        "v = function(foo) { return typeof foo === 'object' && foo != null }",
        "v = function(foo) { return typeof foo == 'object' && !!foo }",
    );
    test(
        "v = function(foo) { return typeof foo == 'object' && foo != null }",
        "v = function(foo) { return typeof foo == 'object' && !!foo }",
    );
    test(
        "v = function(foo) { return typeof foo !== 'object' || foo === null }",
        "v = function(foo) { return typeof foo != 'object' || !foo }",
    );
    test(
        "v = function(foo) { return typeof foo != 'object' || foo === null }",
        "v = function(foo) { return typeof foo != 'object' || !foo }",
    );
    test(
        "v = function(foo) { return typeof foo !== 'object' || foo == null }",
        "v = function(foo) { return typeof foo != 'object' || !foo }",
    );
    test(
        "v = function(foo) { return typeof foo != 'object' || foo == null }",
        "v = function(foo) { return typeof foo != 'object' || !foo }",
    );
    test(
        "v = function(foo, bar) { return typeof foo === 'object' && foo !== null && bar !== 1 }",
        "v = function(foo, bar) { return typeof foo == 'object' && !!foo && bar !== 1 }",
    );
    test(
        "v = function(foo, bar) { return bar !== 1 && typeof foo === 'object' && foo !== null }",
        "v = function(foo, bar) { return bar !== 1 && typeof foo == 'object' && !!foo }",
    );
    test(
        "v = function(foo, bar) { return typeof foo === 'object' && foo !== null || bar !== 1 }",
        "v = function(foo, bar) { return typeof foo == 'object' && !!foo || bar !== 1 }",
    );
    test(
        "v = function(foo, bar) { return bar !== 1 || typeof foo === 'object' && foo !== null }",
        "v = function(foo, bar) { return bar !== 1 || typeof foo == 'object' && !!foo }",
    );
    test(
        "v = function(foo, bar) { return (typeof foo !== 'object' || foo === null) && bar !== 1 }",
        "v = function(foo, bar) { return (typeof foo != 'object' || !foo) && bar !== 1 }",
    );
    test(
        "v = function(foo, bar) { return bar !== 1 && (typeof foo !== 'object' || foo === null) }",
        "v = function(foo, bar) { return bar !== 1 && (typeof foo != 'object' || !foo) }",
    );
    test_same(
        "v = function(foo, bar) { return bar !== 1 && typeof foo != 'object' || foo === null }",
    );
    test_same(
        "v = function(foo, bar) { return typeof foo != 'object' || foo === null && bar !== 1 }",
    );
    test_same("var foo; v = typeof foo.a == 'object' && foo.a !== null"); // cannot be folded because accessing foo.a might have a side effect
    test_same("v = foo !== null && typeof foo == 'object'"); // cannot be folded because accessing foo might have a side effect
    test_same("v = typeof foo == 'object' && foo !== null"); // cannot be folded because accessing foo might have a side effect
    test_same("v = function(foo, bar) { return typeof foo == 'object' && bar !== null }");
    test_same("v = function(foo) { return typeof foo == 'string' && foo !== null }");

    test("var foo; v = typeof foo === 'object' && foo !== null", "var foo; v = !1");
}

#[test]
fn test_fold_is_object_and_not_null_minted_then_dropped() {
    // Exercises same-pass mint-then-drop through `DroppedSubtreeCollector`.
    // The fresh references carry their semantic scope, so post-flush
    // reachability observes them without a separate mint log.
    test("function f(a) { return 1; if (typeof a === 'object' && a !== null) b(a); } f();", "");
}

#[test]
fn test_swap_binary_expressions() {
    test_same("v = a === 0");
    test("v = 0 === a", "v = a === 0");
    test_same("v = a === '0'");
    test("v = '0' === a", "v = a === '0'");
    test("v = a === `0`", "v = a === '0'");
    test("v = `0` === a", "v = a === '0'");
    test_same("v = a === void 0");
    test("v = void 0 === a", "v = a === void 0");

    test_same("v = a !== 0");
    test("v = 0 !== a", "v = a !== 0");
    test_same("v = a == 0");
    test("v = 0 == a", "v = a == 0");
    test_same("v = a != 0");
    test("v = 0 != a", "v = a != 0");
}

#[test]
fn test_remove_unary_plus() {
    test("v = 1 - +foo", "v = 1 - foo");
    test("v = +foo - 1", "v = foo - 1");
    test_same("v = 1n - +foo");
    test_same("v = +foo - 1n");
    test_same("v = +foo - bar");
    test_same("v = foo - +bar");
    test_same("v = 1 + +foo"); // cannot compress into `1 + foo` because `foo` can be a string

    test("v = +d / 1000", "v = d / 1000");
    test("v = 1000 * +d", "v = 1000 * d");
    test("v = +d * 1000", "v = d * 1000");
    test("v = 2 - +this._x.call(null, node.data)", "v = 2 - this._x.call(null, node.data)");

    test("v = 5 | +b", "v = 5 | b");
    test("v = +b | 5", "v = b | 5");
    test("v = 7 & +c", "v = 7 & c");
    test("v = 3 ^ +d", "v = 3 ^ d");
    // Don't remove - unsafe for BigInt operations
    test_same("v = a - +b");
    test_same("v = +a - b");
    test_same("v = a | +b");
    test_same("v = +a | b");
}

/// `+a` converts `a` as soon as `a` is evaluated, while `a - n` converts it only
/// after `n` has been evaluated too. A right operand with a side effect can
/// therefore change what the conversion sees:
///
/// ```js
/// var xs = [];
/// (+xs) - (xs.push(1), 0); // 0, converted while `xs` was still empty
/// xs - (xs.push(1), 0);    // 1, converted after `xs` grew
/// ```
///
/// The right operand is evaluated before either conversion happens, so `+` in
/// that position can still go.
#[test]
fn test_remove_unary_plus_evaluation_order() {
    // The right operand affects the conversion.
    test_same("v = +xs - (xs.push(1), 0)");
    test_same("v = +xs * f()");
    test_same("v = +xs | g.h");
    test_same("v = +xs - obj.n");

    // A side-effect-free right operand cannot.
    test("v = +xs - 1", "v = xs - 1");
    test("v = +xs * 1e3", "v = xs * 1e3");
    test("v = +xs - (2 * 3)", "v = xs - 6");
    test("function f(x, a) { return +a - +!!x }", "function f(x, a) { return a - +!!x }");
    test("function f(x, a) { return +a * +(x > 1) }", "function f(x, a) { return a * +(x > 1) }");

    // The left operand is evaluated first either way.
    test("v = (xs.push(1), 0) - +xs", "v = (xs.push(1), 0 - xs)");
}

#[test]
fn test_fold_loose_equals_undefined() {
    test_same("v = foo != null");
    test("v = foo != undefined", "v = foo != null");
    test("v = foo != void 0", "v = foo != null");
    test("v = undefined != foo", "v = foo != null");
    test("v = void 0 != foo", "v = foo != null");
}

#[test]
fn test_property_key() {
    // Object Property
    test(
        "v = { '0': _, 'a': _, [1]: _, ['1']: _, ['b']: _, ['c.c']: _, '1.1': _, '😊': _, 'd.d': _ }",
        "v = {  0: _,   a: _,    1: _,     1: _,     b: _,   'c.c': _, '1.1': _, '😊': _, 'd.d': _ }",
    );
    // AssignmentTargetPropertyProperty
    test(
        "({ '0': _, 'a': _, [1]: _, ['1']: _, ['b']: _, ['c.c']: _, '1.1': _, '😊': _, 'd.d': _ } = {})",
        "({  0: _,   a: _,    1: _,   1: _,     b: _,   'c.c': _, '1.1': _, '😊': _, 'd.d': _ } = {})",
    );
    // Binding Property
    test(
        "var { '0': _, 'a': _, [1]: _, ['1']: _, ['b']: _, ['c.c']: _, '1.1': _, '😊': _, 'd.d': _ } = {}",
        "var {  0: _,   a: _,    1: _,   1: _,     b: _,   'c.c': _, '1.1': _, '😊': _, 'd.d': _ } = {}",
    );
    // Method Definition
    test(
        "class F { '0'(){}; 'a'(){}; [1](){}; ['1'](){}; ['b'](){}; ['c.c'](){}; '1.1'(){}; '😊'(){}; 'd.d'(){} }",
        "class F {  0(){};   a(){};    1(){};    1(){};     b(){};   'c.c'(){}; '1.1'(){}; '😊'(){}; 'd.d'(){} }",
    );
    // Property Definition
    test(
        "class F { '0' = _; 'a' = _; [1] = _; ['1'] = _; ['b'] = _; ['c.c'] = _; '1.1' = _; '😊' = _; 'd.d' = _ }",
        "class F {  0 = _;   a = _;    1 = _;    1 = _;     b = _;   'c.c' = _; '1.1' = _; '😊' = _; 'd.d' = _ }",
    );
    // Accessor Property
    test(
        "class F { accessor '0' = _; accessor 'a' = _; accessor [1] = _; accessor ['1'] = _; accessor ['b'] = _; accessor ['c.c'] = _; accessor '1.1' = _; accessor '😊' = _; accessor 'd.d' = _ }",
        "class F { accessor  0 = _;  accessor  a = _;    accessor 1 = _;accessor     1 = _; accessor     b = _; accessor   'c.c' = _; accessor '1.1' = _; accessor '😊' = _; accessor 'd.d' = _ }",
    );

    test("class C { ['-1']() {} }", "class C { '-1'() {} }");

    // Negative and non-finite numeric keys keep their brackets.
    // <https://github.com/oxc-project/oxc/issues/27834>
    test_same("v = { [-2]: _ }");
    test_same("v = { [-1]() {} }");
    test_same("({ [-2]: _ } = {})");
    test_same("var { [-2]: _ } = {}");
    test_same("class C { [-2] = _; static [-3]() {} }");
    test_same("class C { accessor [-2] = _ }");
    test("var { [Infinity]: _ } = {}", "var { [1e400]: _ } = {}");
    test("var { [-Infinity]: _ } = {}", "var { [-1e400]: _ } = {}");
    test_same("class C { [NaN]() {} }");
    test_same("v = { [-0]: _ }");

    // <https://tc39.es/ecma262/2024/multipage/ecmascript-language-expressions.html#sec-runtime-semantics-propertydefinitionevaluation>
    test_same("v = ({ ['__proto__']: 0 })"); // { __proto__: 0 } will have `isProtoSetter = true`
    test("v = ({ ['__proto__']() {} })", "v = ({ __proto__() {} })");
    test("({ ['__proto__']: _ } = {})", "({ __proto__: _ } = {})");
    test("class C { ['__proto__'] = 0 }", "class C { __proto__ = 0 }");
    test("class C { ['__proto__']() {} }", "class C { __proto__() {} }");
    test("class C { accessor ['__proto__'] = 0 }", "class C { accessor __proto__ = 0 }");
    test("class C { static ['__proto__'] = 0 }", "class C { static __proto__ = 0 }");
    test(
        "class C { static accessor ['__proto__'] = 0 }",
        "class C { static accessor __proto__ = 0 }",
    );

    // A key with a lone surrogate keeps its string form without brackets.
    test("v = { ['\\uD800']: 2 }", "v = { '\\uD800': 2 }");
    test("v = ({ ['__proto__\\uD800']: 0 })", "v = ({ '__proto__\\uD800': 0 })");
    test("({ ['\\uD800']: _ } = {})", "({ '\\uD800': _ } = {})");
    test("var { ['\\uD800']: _ } = {}", "var { '\\uD800': _ } = {}");
    test(
        "class C { ['\\uD800'] = 1; static ['prototype\\uD800']() {} }",
        "class C { '\\uD800' = 1; static 'prototype\\uD800'() {} }",
    );
    test(
        "class C { accessor ['constructor\\uD800'] = 1 }",
        "class C { accessor 'constructor\\uD800' = 1 }",
    );

    // Patch KATAKANA MIDDLE DOT and HALFWIDTH KATAKANA MIDDLE DOT
    // <https://github.com/oxc-project/unicode-id-start/pull/3>
    test_same("x = { 'x・': 0 };");
    test_same("x = { 'x･': 0 };");
    test_same("x = y['x・'];");
    test_same("x = y['x･'];");

    // <https://tc39.es/ecma262/2024/multipage/ecmascript-language-functions-and-classes.html#sec-static-semantics-classelementkind>
    // <https://tc39.es/ecma262/2024/multipage/ecmascript-language-functions-and-classes.html#sec-class-definitions-static-semantics-early-errors>
    // <https://arai-a.github.io/ecma262-compare/?pr=2417&id=sec-class-definitions-static-semantics-early-errors>
    test_same("class C { static ['prototype']() {} }"); // class C { static prototype() {} } is an early error
    test_same("class C { static ['prototype'] = 0 }"); // class C { prototype = 0 } is an early error
    test_same("class C { static accessor ['prototype'] = 0 }"); // class C { accessor prototype = 0 } is an early error
    test("class C { ['prototype']() {} }", "class C { prototype() {} }");
    test("class C { 'prototype'() {} }", "class C { prototype() {} }");
    test("class C { ['prototype'] = 0 }", "class C { prototype = 0 }");
    test("class C { 'prototype' = 0 }", "class C { prototype = 0 }");
    test("class C { accessor ['prototype'] = 0 }", "class C { accessor prototype = 0 }");
    test_same("class C { ['constructor'] = 0 }"); // class C { constructor = 0 } is an early error
    test_same("class C { accessor ['constructor'] = 0 }"); // class C { accessor constructor = 0 } is an early error
    test_same("class C { static ['constructor'] = 0 }"); // class C { static constructor = 0 } is an early error
    test_same("class C { static accessor ['constructor'] = 0 }"); // class C { static accessor constructor = 0 } is an early error
    test_same("class C { ['constructor']() {} }"); // computed `constructor` is not treated as a constructor
    test("class C { 'constructor'() {} }", "class C {}");
    test_same("class C { *['constructor']() {} }"); // class C { *constructor() {} } is an early error
    test_same("class C { async ['constructor']() {} }"); // class C { async constructor() {} } is an early error
    test_same("class C { async *['constructor']() {} }"); // class C { async *constructor() {} } is an early error
    test_same("class C { get ['constructor']() {} }"); // class C { get constructor() {} } is an early error
    test_same("class C { set ['constructor'](v) {} }"); // class C { set constructor(v) {} } is an early error
    test("class C { static ['constructor']() {} }", "class C { static constructor() {} }");
    test("class C { static 'constructor'() {} }", "class C { static constructor() {} }");
    test_same("class C { ['#constructor'] = 0 }"); // class C { #constructor = 0 } is an early error
    test_same("class C { accessor ['#constructor'] = 0 }"); // class C { accessor #constructor = 0 } is an early error
    test_same("class C { ['#constructor']() {} }"); // class C { #constructor() {} } is an early error
    test_same("class C { static ['#constructor'] = 0 }"); // class C { static #constructor = 0 } is an early error
    test_same("class C { static accessor ['#constructor'] = 0 }"); // class C { static accessor #constructor = 0 } is an early error
    test_same("class C { static ['#constructor']() {} }"); // class C { static #constructor() {} } is an early error
}

#[test]
fn fold_function_spread_args() {
    test_same("f(...a)");
    test_same("f(...a, ...b)");
    test_same("f(...a, b, ...c)");
    test_same("new F(...a)");

    test("f(...[])", "f()");
    test("f(...[1])", "f(1)");
    test("f(...[1, 2])", "f(1, 2)");
    test("f(...[1,,,3])", "f(1, void 0, void 0, 3)");
    test("f(a, ...[])", "f(a)");
    test("new F(...[])", "new F()");
    test("new F(...[1])", "new F(1)");

    test("f(...[1], ...a)", "f(1, ...a)");
    test("f(...[1, , 3], ...a)", "f(1, void 0, 3, ...a)");
    test("new F(...[1], ...a)", "new F(1, ...a)");
}

#[test]
fn test_fold_boolean_constructor() {
    test("var a = Boolean(true)", "var a = !0");
    // Don't fold the existence check to preserve behavior
    test("var a = Boolean?.(true)", "var a = Boolean?.(!0)");

    test("var a = Boolean(false)", "var a = !1");
    // Don't fold the existence check to preserve behavior
    test("var a = Boolean?.(false)", "var a = Boolean?.(!1)");

    test("var a = Boolean(1)", "var a = !0");
    // Don't fold the existence check to preserve behavior
    test_same("var a = Boolean?.(1)");

    test("var a = Boolean(x)", "var a = !!x");
    // Don't fold the existence check to preserve behavior
    test_same("var a = Boolean?.(x)");

    test("var a = Boolean({})", "var a = !0");
    // Don't fold the existence check to preserve behavior
    test_same("var a = Boolean?.({})");

    test("var a = Boolean()", "var a = !1;");
    test_same("var a = Boolean(!0, !1);");
}

#[test]
fn test_fold_string_constructor() {
    test("x = String()", "x = ''");
    test("var a = String(23)", "var a = '23'");
    // Don't fold the existence check to preserve behavior
    test_same("var a = String?.(23)");

    test("var a = String('hello')", "var a = 'hello'");
    test("var a = String(true)", "var a = 'true'");
    test("var a = String(!0)", "var a = 'true'");
    // Don't fold the existence check to preserve behavior
    test_same("var a = String?.('hello')");

    test("var s = Symbol(), a = String(s);", "var a = String(Symbol());");

    test_same("var a = String('hello', bar());");
    test_same("var a = String({valueOf: function() { return 1; }});");
}

#[test]
fn test_fold_number_constructor() {
    test("x = Number()", "x = 0");
    test("x = Number(true)", "x = 1");
    test("x = Number(false)", "x = 0");
    test("x = Number('foo')", "x = NaN");
    test("x = Number(+'2.5')", "x = 2.5");
    test("x = Number(-'2.5')", "x = -2.5");
    test("x = Number(+-'2.5')", "x = -2.5");
    test("x = Number(-'0')", "x = -0");
    test("x = Number(-'foo')", "x = NaN");
    test("x = Number(void 0)", "x = NaN");
    test_same("x = Number(-y)");
    test_same("x = Number(+1n)");
    test_same("x = Number(-1n)");
    test_same("x = Number(void f())");
    test_same("x = Number([f(), 1])");
}

#[test]
fn test_fold_big_int_constructor() {
    test("var x = BigInt(1n)", "var x = 1n");
    test_same("BigInt()");
    test("BigInt(1)", "");
}

#[test]
fn optional_catch_binding() {
    test("try { foo } catch(e) {}", "try { foo } catch {}");
    test("try { foo } catch(e) {foo}", "try { foo } catch {foo}");
    test_same("try { foo } catch(e) { bar(e) }");
    test_same("try { throw 'caught'; } catch (e) { eval('console.log(e)'); }");
    test_same("try { throw 'caught'; } catch (e) { function f() { eval('console.log(e)') } f() }");
    test_same("try { foo } catch([e]) {}");
    test_same("try { foo } catch({e}) {}");
    test_same("try { foo } catch(e) { var e = baz; bar(e) }");
    // catch param must be kept when body has a same-named var. Removing
    // the param would change which binding the assignment targets.
    test_same("try { foo } catch(e) { var e = 2 }");
    test_same("try { foo } catch(e) { var e = 2 } bar(e)");
    test_same("try { foo } catch(e) { var {e} = obj }");
    test_same("try { foo } catch(e) { var [e] = arr }");

    // var inside a function does NOT interact with the catch parameter;
    // var doesn't hoist out of functions, so the catch param can be removed.
    // The side-effect-free IIFE itself is then dropped; the empty `catch`
    // still proves the param was safely removed.
    test("try { foo } catch(e) { (function() { var e = 2 })() }", "try { foo } catch {}");
    test(
        "try { foo } catch(e) { function f() { var e = 2 } }",
        "try { foo } catch { function f() { var e = 2 } }",
    );

    test_same(
        r#"var a = "PASS";
    try {
    throw "FAIL1";
    } catch (a) {
    var a = "FAIL2";
    }
    console.log(a);"#,
    );

    // Regression tests for https://github.com/oxc-project/oxc/issues/17307
    test(
        "try {} catch (e) { try {} catch (e) { var e = 'e'; console.log(e === 'e') } } console.log(e === undefined)",
        "try {} catch { var e } console.log(!0)",
    );
    test(
        "try { throw 1 } catch (e) { try { throw 2 } catch (e) { var e = 'e'; console.log(e === 'e') } } console.log(e === undefined)",
        "try { throw 1 } catch { try { throw 2 } catch (e) { var e = 'e'; console.log(e === 'e') } } console.log(e === void 0)",
    );

    test_target_same("try { foo } catch(e) {}", "chrome65");
}

/// Once a `var` redeclaring a catch parameter is removed, the catch parameter can
/// be removed in the same run: <https://github.com/oxc-project/oxc/issues/27548>
#[test]
fn optional_catch_binding_after_removed_var() {
    test_smallest(
        "export function f() { try { x() } catch (a) { var a } }",
        "export function f() { try { x() } catch {} }",
    );
    // Each `var` also redeclares the enclosing binding.
    test_smallest(
        "export function f() { try { x() } catch (e) { var e; var e } }",
        "export function f() { try { x() } catch {} }",
    );
    // Removed by dead code elimination (`KeepVar`).
    test_smallest(
        "export function f() { try { x() } catch (e) { if (0) { var e } } }",
        "export function f() { try { x() } catch {} }",
    );
    test_smallest(
        "export function f() { try { x() } catch (e) { try { y() } catch (e) { var e } } }",
        "export function f() { try { x() } catch { try { y() } catch {} } }",
    );
    // The initializer writes the catch parameter, which is never read.
    test_smallest(
        "export function f() { try { x() } catch (e) { var e = 1 } }",
        "export function f() { try { x() } catch {} }",
    );
    // A dead nested catch's `var`, kept by `KeepVar` in the body of an outer catch whose
    // parameter is still read.
    test_smallest(
        "export function f() { try { x() } catch (e) { if (0) { try { y() } catch (e) { var e } } return e } }",
        "export function f() { try { x() } catch (e) { return e } }",
    );
    // An unreachable initializer-free `var` skips the drop walk, but `KeepVar`
    // can still change its symbol when the catch parameter is unused.
    test_same_smallest("export function f() { try { x() } catch (e) { return; var e } return e }");
    test_smallest(
        "export function f() { try { x() } catch (e) { return; var e; var e } return e }",
        "export function f() { try { x() } catch (e) { return; var e, e } return e }",
    );
    test_same_smallest(
        "export function f() { var e = 1; try { x() } catch (e) { return; var e } return e }",
    );
    // A referenced catch parameter must keep its redeclaration link.
    test_same_smallest(
        "export function f() { try { x() } catch (e) { return e; var e } return e }",
    );
    // The `var` is kept, so the catch parameter stays.
    test_smallest(
        "export function f() { try { x() } catch (e) { if (0) var e } return [e] }",
        "export function f() { try { x() } catch (e) { var e } return [e] }",
    );
    test_same_smallest("export function f() { try { x() } catch (e) { var e = 1; return e } }");
    test_smallest(
        "export function f() { try { x() } catch (e) { if (0) { var e } return e } }",
        "export function f() { try { x() } catch (e) { var e; return e } }",
    );
}

#[test]
fn test_remove_name_from_expressions() {
    test("var a = function f() {}", "var a = function () {}");
    test_same("var a = function f() { return f; }");
    test_same("var a = function f() { return eval('f'); }");

    test("var a = class C {}", "var a = class {}");
    test_same("var a = class C { foo() { return C } }");
    test_same("var a = class C { foo() { return eval('C') } }");

    let options = CompressOptions {
        keep_names: CompressOptionsKeepNames::function_only(),
        ..default_options()
    };
    test_same_options("var a = function f() {}", &options);

    let options =
        CompressOptions { keep_names: CompressOptionsKeepNames::class_only(), ..default_options() };
    test_same_options("var a = class C {}", &options);
}

#[test]
fn test_compress_destructuring_assignment_target() {
    test_same("var {y} = x");
    test_same("var {y, z} = x");
    test_same("var {y: z, z: y} = x");
    test("var {y: y} = x", "var {y} = x");
    test("var {y: z, 'z': y} = x", "var {y: z, z: y} = x");
    test("var {y: y, 'z': z} = x", "var {y, z} = x");
    test("var {y: y = f()} = x", "var {y = f()} = x");

    test("({ y: y } = x)", "({ y } = x)");
    test("({ 'y': y } = x)", "({ y } = x)");
    test("({ y: y = 1 } = x)", "({ y = 1 } = x)");
    test("({ y: y = f() } = x)", "({ y = f() } = x)");
    test("({ y: y = y } = x)", "({ y = y } = x)");
    test("({ y: y = function() {} } = x)", "({ y = function() {} } = x)");
    test("({ y: y = f(), z: z } = x)", "({ y = f(), z } = x)");
    test("({ a: { y: y = f() } } = x)", "({ a: { y = f() } } = x)");
    test("[{ y: y = f() }] = x", "[{ y = f() }] = x");
    test("for ({ y: y = f() } of x);", "for ({ y = f() } of x);");
    test("for ({ y: y = f() } in x);", "for ({ y = f() } in x);");
    test(
        "async function g() { for await ({ y: y = f() } of x); }",
        "async function g() { for await ({ y = f() } of x); }",
    );
    test("function* g() { ({ y: y = yield } = x) }", "function* g() { ({ y = yield } = x) }");
    test(
        "async function g() { ({ y: y = await f() } = x) }",
        "async function g() { ({ y = await f() } = x) }",
    );
    test("({ y: y = 1, ...z } = x)", "({ y = 1, ...z } = x)");
    test("({ ['y']: y = 1 } = x)", "({ y = 1 } = x)");
    test_same("({ [y]: y = 1 } = x)");
    test_same("({ y: z = f() } = x)");
    test_same("({ y: a.y = f() } = x)");
}

#[test]
fn test_object_callee_indirect_call() {
    test("Object(f)(1,2)", "f(1, 2)");
    test("(Object(g))(a)", "g(a)");
    test("Object(a.b)(x)", "(0, a.b)(x)");
    test_same("Object?.(f)(1)");
    test("function Object(x){return x} Object(f)(1)", "f(1)");
    test(
        "function Object(x){return other(x)} Object(f)(1)",
        "(function(x) { return other(x); })(f)(1);",
    );
    test_same("Object(...a)(1)");
    test("Object(null)?.(sideEffect())", "({})(sideEffect())");
    test("Object(undefined)?.(sideEffect())", "({})(sideEffect())");
    test_same("Object(value)?.().x");
    test("Object(null)(sideEffect())", "({})(sideEffect())");
}

#[test]
fn test_rewrite_arguments_copy_loop() {
    test_same(
        "async function f() { for (await using r = [], i = 0; i < arguments.length; i++) r[i] = arguments[i]; }",
    );
    test_same(
        "function f() { for (const r = [], i = 0; i < arguments.length; i++) r[i] = arguments[i]; }",
    );
    test_same(
        "function f() { for (using r = [], i = 0; i < arguments.length; i++) r[i] = arguments[i]; }",
    );
    test_same(
        "function f() { for (var r = [], i = 0; i < arguments.length; i--) r[i] = arguments[i]; use(r) }",
    );
    test(
        "function _() { for (var e = arguments.length, r = Array(e), a = 0; a < e; a++) r[a] = arguments[a]; console.log(r) }",
        "function _() { console.log([...arguments]) }",
    );
    test(
        "function _() { for (var e = arguments.length, r = Array(e), a = 0; a < e; a++) { r[a] = arguments[a]; } console.log(r) }",
        "function _() { console.log([...arguments]) }",
    );
    test(
        "function _() { for (var e = arguments.length, r = Array(e), a = 0; a < e; a++) { r[a] = arguments[a] } console.log(r) }",
        "function _() { console.log([...arguments]) }",
    );
    test(
        "function _() { for (var e = arguments.length, r = new Array(e), a = 0; a < e; a++) r[a] = arguments[a]; console.log(r) }",
        "function _() { console.log([...arguments]) }",
    );
    test(
        "function _() { for (var e = arguments.length, r = Array(e > 1 ? e - 1 : 0), a = 1; a < e; a++) r[a - 1] = arguments[a]; console.log(r) }",
        "function _() { var r = [...arguments].slice(1); console.log(r) }",
    );
    test(
        "function _() { for (var e = arguments.length, r = Array(e > 2 ? e - 2 : 0), a = 2; a < e; a++) r[a - 2] = arguments[a]; console.log(r) }",
        "function _() { var r = [...arguments].slice(2); console.log(r) }",
    );
    test(
        "function _() { for (var e = arguments.length, r = [], a = 0; a < e; a++) r[a] = arguments[a]; console.log(r) }",
        "function _() { console.log([...arguments]) }",
    );
    test(
        "function _() { for (var r = [], a = 0; a < arguments.length; a++) r[a] = arguments[a]; console.log(r) }",
        "function _() { console.log([...arguments]) }",
    );
    test(
        "function _() { for (var r = [], a = 1; a < arguments.length; a++) r[a - 1] = arguments[a]; console.log(r) }",
        "function _() { var r = [...arguments].slice(1); console.log(r) }",
    );
    test(
        "function _() { for (var r = [], a = 2; a < arguments.length; a++) r[a - 2] = arguments[a]; console.log(r) }",
        "function _() { var r = [...arguments].slice(2); console.log(r) }",
    );
    test(
        "function _() { for (var e = arguments.length, r = Array(e), a = 0; a < e; a++) r[a] = arguments[a]; }",
        "function _() {}",
    );
    // Unused copy result + consequent must not become illegal `var;` (see `for_stmt.init = None`).
    test(
        "function _(){if(window.__x)for(var n=arguments.length,a=[],i=0;i<n;i++)a[i]=arguments[i]}",
        "function _(){window.__x}",
    );
    test(
        "function _() { for (var e = arguments.length, r = Array(e > 1 ? e - 1 : 0), a = 1; a < e; a++) r[a - 1] = arguments[a] }",
        "function _() {}",
    );
    test_same(
        "function _() { for (var e = arguments.length, r = Array(e), a = 0; a < e; a++) console.log(r[a]); }",
    );
    test(
        "function _() { for (var e = arguments.length, r = Array(e), a = 0; a < e; a++) { r[a] = arguments[a]; console.log(r); } }",
        "function _() { for (var e = arguments.length, r = Array(e), a = 0; a < e; a++) (r[a] = arguments[a], console.log(r)) }",
    );
    test_same(
        "function _() { for (var e = arguments.length, r = Array(e), a = 0; a < e; a++) r[a] += arguments[a]; }",
    );
    test_same(
        "function _() { for (var e = arguments.length, r = Array(e), a = 0; a < e; a++) r[a + 1] = arguments[a]; }",
    );
    test_same(
        "function _() { for (var e = arguments.length, r = Array(e), a = 0; a < e; a++) r[a - 0.5] = arguments[a]; }",
    );
    test(
        "function _() { var arguments; for (var e = arguments.length, r = Array(e), a = 0; a < e; a++) r[a] = arguments[a]; }",
        "function _() { for (var arguments, e = arguments.length, r = Array(e), a = 0; a < e; a++) r[a] = arguments[a]; }",
    );
    test_same(
        "function _() { for (var e = arguments.length, r = Array(e), a = 0; a < e; a++) r[a] = foo[a]; }",
    );
    test_same(
        "function _() { for (var e = arguments.length, r = Array(e), a = 0; a < e; e--) r[a] = arguments[a]; }",
    );
    test_same(
        "function _() { for (var e = arguments.length, r = Array(e), a = 0; a < e; r++) r[a] = arguments[a]; }",
    );
    test(
        "function _() { for (var e = arguments.length, r = Array(e), a = 0; a < r; r++) r[a] = arguments[a]; }",
        "function _() { for (var r = Array(arguments.length), a = 0; a < r; r++) r[a] = arguments[a]; }",
    );
    test(
        "function _() { var arguments; for (var r = [], a = 0; a < arguments.length; a++) r[a] = arguments[a]; }",
        "function _() { for (var arguments, r = [], a = 0; a < arguments.length; a++) r[a] = arguments[a]; }",
    );
    test_same(
        "function _() { for (var e = arguments.length, r = Array(e > 1 ? e - 2 : 0), a = 2; a < e; a++) r[a - 2] = arguments[a]; }",
    );

    test_same_options_source_type(
        "function _() { for (var e = arguments.length, r = Array(e), a = 0; a < e; a++) r[a] = arguments[a]; console.log(r) }",
        SourceType::cjs(),
        &default_options(),
    );

    test_same(
        "for (var e = arguments.length, r = Array(e), a = 0; a < e; a++) r[a] = arguments[a]; console.log(r)",
    );
    test_same(
        "const _ = () => { for (var e = arguments.length, r = Array(e), a = 0; a < e; a++) r[a] = arguments[a]; console.log(r) }",
    );
    test_same(
        "{ let _; for (var e = arguments.length, r = Array(e), a = 0; a < e; a++) r[a] = arguments[a]; console.log(r) }",
    );
    test(
        "function _() { { let _; for (var e = arguments.length, r = Array(e), a = 0; a < e; a++) r[a] = arguments[a]; console.log(r) } }",
        "function _() { { let _; console.log([...arguments]) } }",
    );
    test_same(
        "function _() { for (var e = arguments.length, r = Array(e), a = 0; a < e; a++) r[a] = arguments[a]; console.log(r, e) }",
    );
    test_same(
        "function _() { for (var e = arguments.length, r = Array(e), a = 0; a < e; a++) r[a] = arguments[a]; console.log(r, a) }",
    );

    // A previous pass may fold sibling `var` declarations into the loop initializer.
    // Those bindings must survive even when the copy loop looks otherwise rewritable.
    test(
        "function _() { for (var r = [], a = 0, keep; a < arguments.length; a++) r[a] = arguments[a]; use(r, keep) }",
        "function _() { var r = [...arguments], keep; use(r, keep) }",
    );
    test(
        "function _() { for (var keep, r = [], a = 0; a < arguments.length; a++) r[a] = arguments[a]; use(r, keep) }",
        "function _() { var keep, r = [...arguments]; use(r, keep) }",
    );
    test(
        "function _() { for (var first, second, r = [], a = 0; a < arguments.length; a++) r[a] = arguments[a]; use(r, first, second) }",
        "function _() { var first, second, r = [...arguments]; use(r, first, second) }",
    );
    test(
        "function _() { var items = [], t = 0, i, u, r; for (; t < arguments.length; t++) items[t] = arguments[t]; if (this.list = [], items != null) for (i = 0, u = items; i < u.length; i++) r = u[i], this.list.push(r) }",
        "function _() { var items = [...arguments], i, u, r; if (this.list = [], items != null) for (i = 0, u = items; i < u.length; i++) r = u[i], this.list.push(r) }",
    );
    test(
        "function _() { for (var r = [], a = 0, keep; a < arguments.length; a++) r[a] = arguments[a]; use(keep) }",
        "function _() { var keep; use(keep) }",
    );
    test_same(
        "function _() { for (var r = [], a = 0, keep = side(); a < arguments.length; a++) r[a] = arguments[a]; use(r, keep) }",
    );
    test_same(
        "function _() { for (var keep = side(), r = [], a = 0; a < arguments.length; a++) r[a] = arguments[a]; use(r, keep) }",
    );
    test_same(
        "function _() { for (var keep; a < arguments.length; a++) r[a] = arguments[a]; use(r, keep) }",
    );
}

#[test]
fn test_flatten_nested_chain_expression() {
    test("(a.b)?.c", "a.b?.c");

    test("(a?.b)?.c", "a?.b?.c");
    test("(a?.b?.c)?.d", "a?.b?.c?.d");
    test("(((a?.b)?.c)?.d)?.e", "a?.b?.c?.d?.e");
    test("(a?.b)?.()", "a?.b?.()");
    test("(a?.b)?.(arg)", "a?.b?.(arg)");
    test("(a?.b)?.[0]", "a?.b?.[0]");
    test("(a?.b)?.[key]", "a?.b?.[key]");
    test("(a?.#b)?.c", "a?.#b?.c");
    test_same("a.b?.c");
    test_same("a?.b?.c");
    test_same("(a?.b).c");
}

#[test]
fn test_flatten_array_spread_elements() {
    test("var y = [3, 4, ...[1, 2]]", "var y = [3, 4, 1, 2]");
    test("var y = [...[1, 2], 3, 4]", "var y = [1, 2, 3, 4]");
    test("var y = [...[1, 2], ...[3, 4]]", "var y = [1, 2, 3, 4]");
    test("var y = [1, ...[], 2]", "var y = [1, 2]");
    test("var y = [...[1, , 3]]", "var y = [1, void 0, 3]");
    test("var y = [...[1, ...[2, 3]]]", "var y = [1, 2, 3]");
    test("var y = [1, , ...[2, 3]]", "var y = [1, , 2, 3]");
    test_same("var y = [...x]");
    test_same("var y = [1, ...x, 2]");
    test("var x = [1, 2]; var y = [3, 4, ...x]", "var y = [3, 4, 1, 2]");
    test("var x = [1, 2]; var y = [0, ...x, ...x]", "var x = [1, 2], y = [0, ...x, ...x]");
    test("var x = [1, ...[2, 3]]; var y = [4, ...x]", "var y = [4, 1, 2, 3]");
    test("var x = [1, , 3]; var y = [0, ...x]", "var y = [0, 1, void 0, 3]");
    test("var x = []; var y = [1, ...x, 2]", "var y = [1, 2]");
    test("var x = [1, 2]; var y = [0, , ...x]", "var y = [0, , 1, 2]");
    test("var x = [1, 2]; var y = [0, ...x, 3]", "var y = [0, 1, 2, 3]");
    test("var x=[30,40];var y = [10,...[],20,...x,50];", "var y = [10,20,30,40,50]");
    test_same("var y = [0, ...[1, , , 3]]");
    test("var y = [...[1, , ,], ...[, 2], , 2];", "var y = [...[1, , , ], void 0, 2, , 2];");
}

#[test]
fn test_return_array_sequences() {
    test_smallest(
        "export function run(a,b,c){return [(c(),a),(c(),b)]}",
        "export function run(a,b,c){return c(),c(),[a,b]}",
    );
    test_smallest(
        "export function run(a,b,c){return [(c(),a),(c(a=1),b)]}",
        "export function run(a,b,c){return c(),[a,(c(a=1),b)]}",
    );
    test_smallest(
        "export function run(a,b,c){return [(c(),a.v),(c(),b)]}",
        "export function run(a,b,c){return c(),[a.v,(c(),b)]}",
    );
    test_same_smallest("export function run(a,b,c){return [...a,(c(),b)]}");
}

#[test]
fn test_fold_sequence_expression() {
    test("(a(), b) + c", "a(), b + c");
    test("(a(), b, c) + d", "a(), b, c + d");

    test("(a(), b) || c", "a(), b || c");
    test("(a(), b) && c", "a(), b && c");
    test("(a(), b, c) || d", "a(), b, c || d");

    test("-(a(), b)", "a(), -b");
    test("~(a(), b)", "a(), ~b");
    test("-(a(), b, c)", "a(), b, -c");

    test("function* a() { yield (c(1), 2) }", "function* a() { c(1), yield 2 }");
    test("function* a() { b(yield (c(1), 2)) }", "function* a() { b((c(1), yield 2)) }");
    test("function* a() { yield (c(1), d(2), 3) }", "function* a() { c(1), d(2), yield 3 }");

    test("async function a() { await (c(1), 2) }", "async function a() { c(1), await 2 }");
    test("async function a() { b(await (c(1), 2)) }", "async function a() { b((c(1), await 2)) }");
    test(
        "async function a() { await (c(1), d(2), 3) }",
        "async function a() { c(1), d(2), await 3 }",
    );
}

#[test]
fn test_substitute_yield_expression() {
    test("function* a() { yield 2 }", "function* a() { yield 2; }");
    test("function* a() { yield void 0; }", "function* a() { yield; }");
    test("function* a() { yield undefined; }", "function* a() { yield; }");
    test("function* a() { yield fn(); }", "function* a() { yield fn(); }");
    test_same("function* a() { yield* void 0; }");
    test("function* a() { yield* undefined; }", "function* a() { yield* void 0; }");
    test("function* a() { yield* fn(); }", "function* a() { yield* fn(); }");
    test_same("function* a(undefined) { yield undefined; }");
}
