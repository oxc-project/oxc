use crate::{test, test_same, test_target};

#[track_caller]
fn test_value(code: &str, expected: &str) {
    test(format!("x = {code}").as_str(), format!("x = {expected}").as_str());
}

#[track_caller]
fn test_same_value(code: &str) {
    test_same(format!("x = {code}").as_str());
}

#[test]
fn test_object_keys() {
    test_value("Object.keys({})", "[]");
    test_value("Object['keys']({b: 1, a: 2, b: 3})", "['b', 'a']");
    test_value(
        "Object.keys({b: 1, 10: 0, '2': 1, a: 2, 2n: 3, 0: 4, ['c']: 5})",
        "['0', '2', '10', 'b', 'a', 'c']",
    );
    test_value(
        "Object.keys({a: 1, '01': 2, 4294967295: 3, 4294967294: 4, '-0': 5, '+1': 6})",
        "['4294967294', 'a', '01', '4294967295', '-0', '+1']",
    );
    test_value("Object.keys({__proto__: {a: 1}, b: 2})", "['b']");
    test_value("Object.keys({'__proto__': null, ['__proto__']: 1})", "['__proto__']");
    test_value("Object.keys({__proto__() {}})", "['__proto__']");
    test(
        "function f(__proto__) { return Object.keys({__proto__}) }",
        "function f(__proto__) { return ['__proto__'] }",
    );
    test_value("Object.keys({get a() { throw 1 }, b() {}, set a(v) { g(v) }})", "['a', 'b']");
    test_value(r"Object.keys({'\uD800': 1, '\uD801': 2})", r"['\uD800', '\uD801']");
    test_value("Object.keys({a: 0, b: 1}).length", "2");
    test_value("Object.keys({a: 0, 3: 1})[0]", "'3'");
    test_value("Object.keys({1e20: 0})", "['100000000000000000000']");
    test_value("Object.keys({[true]: 1, [-1]: 2})", "['true', '-1']");
    test_value("Object.keys([])", "[]");
    test_value("Object.keys([1, 2, 3])", "['0', '1', '2']");
    test_value("Object.keys([1, , 3])", "['0', '2']");
    test_value("Object.keys([,,])", "[]");
    test_value("Object.keys(true)", "[]");
    test_value("Object.keys(-42)", "[]");
    test_value("Object.keys(10n)", "[]");
    test_value("Object.keys(/a/)", "[]");
}

#[test]
fn test_object_keys_no_fold() {
    test_same("function f(Object) { return Object.keys({a: 1}) }");
    test_same_value("other.keys({a: 1})");
    test_same_value("Object.keys()");
    test_same_value("Object.keys(null)");
    test_same_value("Object.keys(void 0)");
    test_same_value("Object.keys(...args)");
    test_same_value("Object.keys({}, f())");
    test_same_value("Object.keys(obj)");
    test_same_value("Object.keys({[key]: 1})");
    test_same_value("Object.keys({[f()]: 1})");
    test_same_value("Object.keys({...obj})");
    test_same_value("Object.keys({a: f(), a: 2})");
    test_same_value("Object.keys({__proto__: f()})");
    test_same_value("Object.keys([f()])");
    test_same_value("Object.keys([...items])");
    test_same_value("Object.keys('abc')");
}

#[test]
fn test_array_index_of() {
    test_value("[].indexOf(1)", "-1");
    test_value("[].lastIndexOf()", "-1");
    test_value("['a', 'b', 'a'].indexOf('a')", "0");
    test_value("['a', 'b', 'a'].lastIndexOf('a')", "2");
    test_value("['1', true, 1n, 1].indexOf(1)", "3");
    test_value("[1, 1n, '1'].lastIndexOf(1n)", "1");
    test_value("[NaN].indexOf(NaN)", "-1");
    test_value("[-0].lastIndexOf(0)", "0");
    test_value("[null, undefined].indexOf()", "1");
    test_value("[undefined, null, undefined].lastIndexOf()", "2");
    test_value("[1, 2, 1].indexOf(1, -2)", "2");
    test_value("[1, 2, 1].lastIndexOf(1, -2)", "0");
    test_value("[1, 2, 1].indexOf(1, '1.9')", "2");
    test_value("[1, 2, 1].lastIndexOf(1, -1.9)", "2");
    test_value("[1, 2, 1].lastIndexOf(1, undefined)", "0");
    test_value("[1, 2, 1].lastIndexOf(1, NaN)", "0");
    test_value("[1].indexOf(1, Infinity)", "-1");
    test_value("[1].indexOf(1, -Infinity)", "0");
    test_value("[1].lastIndexOf(1, Infinity)", "0");
    test_value("[1].lastIndexOf(1, -2)", "-1");
    test_same_value("[1, , 3].indexOf(2)");
    test_same_value("[...items].lastIndexOf(1)");
    test_same_value("[1].indexOf(...args)");
    test_same_value("[1].lastIndexOf(1, ...args)");
    test_same_value("[1].indexOf(1, 0n)");
    test_same_value("[1].indexOf(1, [{toString() { return f() }}, 2])");
    test_same_value("[1].lastIndexOf(value)");
    test_same_value("[1].indexOf(1, start)");
    test_same_value("[1, void f()].indexOf(1)");
    test_same_value("[void f(), 1].lastIndexOf(1)");
    test_same_value("[1].indexOf(void f())");
    test_same_value("[1].lastIndexOf(1, void f())");
    test_same_value("[1].indexOf(1, 0, f())");
}

#[test]
fn test_array_includes() {
    test_value("[1, 2, 3].includes(2)", "!0");
    test_value("[].includes()", "!1");
    test_value("[null, undefined].includes()", "!0");
    test_value("['1', true, 1n].includes(1)", "!1");
    test_value("[NaN].includes(NaN)", "!0");
    test_value("[NaN, 1].includes(NaN, 1)", "!1");
    test_value("[-0].includes(0)", "!0");
    test_value("[1, 2, 3].includes(2, -2)", "!0");
    test_value("[1, 2, 3].includes(2, -1.9)", "!1");
    test_value("[1].includes(1, Infinity)", "!1");
    test_same_value("[, 1].includes()");
    test_same_value("[...items].includes(1)");
    test_same_value("[1].includes(value)");
    test_same_value("[1].includes(1, 0n)");
    test_same_value("[1, void f()].includes(1)");
    test_same_value("[1].includes(void f())");
    test_same_value("[1].includes(1, void f())");
}

#[test]
fn test_string_includes() {
    test_value("'abc'.includes('b')", "!0");
    test_value("'abc'.includes('B')", "!1");
    test_value("'abc'.includes('b', 2)", "!1");
    test_value("'abc'.includes('bc', '1.9')", "!0");
    test_value("'abc'.includes('a', -1)", "!0");
    test_value("'abc'.includes('', Infinity)", "!0");
    test_value("'undefined'.includes()", "!0");
    test_value("'123'.includes(2)", "!0");
    test_value("'😀x'.includes('x', 2)", "!0");
    test_value(r"'😀'.includes('\uDE00', 1)", "!0");
    test_value(r"'😀'.includes('\uD83D', 1)", "!1");
    test_same_value("'abc'.includes(/b/)");
    test_same_value("'abc'.includes({ [Symbol.match]: !0 })");
    test_same_value("'abc'.includes('a', 0n)");
    test_same_value("'abc'.includes('a', { valueOf() { return f() } })");
    test_same_value("'abc'.includes(needle)");
    test_same_value("'abc'.includes('b', start)");
    test_same_value("'abc'.includes(...args)");
    test_same_value("'abc'.includes(void f())");
    test_same_value("'abc'.includes('a', void f())");
    test_same_value("'abc'.includes('a', 0, f())");
}

#[test]
fn test_string_ends_with() {
    test_value("'abc'.endsWith('c')", "!0");
    test_value("'abc'.endsWith('C')", "!1");
    test_value("'abc'.endsWith('b')", "!1");
    test_value("'abc'.endsWith('ab', '2.9')", "!0");
    test_value("'abc'.endsWith('ab', 1)", "!1");
    test_value("'abc'.endsWith('c', undefined)", "!0");
    test_value("'abc'.endsWith('c', NaN)", "!1");
    test_value("'abc'.endsWith('c', Infinity)", "!0");
    test_value("'abc'.endsWith('', -1)", "!0");
    test_value("'undefined'.endsWith()", "!0");
    test_value("'123'.endsWith(3)", "!0");
    test_value("'😀x'.endsWith('😀', 2)", "!0");
    test_value(r"'😀'.endsWith('\uDE00')", "!0");
    test_value(r"'😀'.endsWith('\uD83D', 1)", "!0");
    test_same_value("'abc'.endsWith(/c/)");
    test_same_value("'abc'.endsWith({ [Symbol.match]: !0 })");
    test_same_value("'abc'.endsWith('', 0n)");
    test_same_value("'abc'.endsWith('c', { valueOf() { return f() } })");
    test_same_value("'abc'.endsWith(needle)");
    test_same_value("'abc'.endsWith('c', end)");
    test_same_value("'abc'.endsWith(...args)");
    test_same_value("'abc'.endsWith(void f())");
    test_same_value("'abc'.endsWith('c', void f())");
    test_same_value("'abc'.endsWith('c', 3, f())");
}

#[expect(clippy::literal_string_with_formatting_args)]
#[test]
fn test_string_index_of() {
    test("x = 'abcdef'.indexOf('g')", "x = -1");
    test("x = 'abcdef'.indexOf('b')", "x = 1");
    test("x = 'abcdefbe'.indexOf('b', 2)", "x = 6");
    test("x = 'abcdef'.indexOf('bcd')", "x = 1");
    test("x = 'abcdefsdfasdfbcdassd'.indexOf('bcd', 4)", "x = 13");
    test("x = 'undefined'.indexOf()", "x = 0");
    test("x = 'abcdef'.indexOf()", "x = -1");
    test_same("x = 'abcdef'.indexOf(...a, 1)");
    test_same("x = 'abcdef'.indexOf('b', ...a)");
    test_same("x = 'abcdef'.indexOf(a, 1)");
    test_same("x = 'abcdef'.indexOf('b', a)");

    test("x = 'abcdef'.lastIndexOf('b')", "x = 1");
    test("x = 'abcdefbe'.lastIndexOf('b')", "x = 6");
    test("x = 'abcdefbe'.lastIndexOf('b', 5)", "x = 1");
    test("x = 'undefined'.lastIndexOf()", "x = 0");
    test("x = 'abcdef'.lastIndexOf()", "x = -1");

    test("x = 'abc1def'.indexOf(1)", "x = 3");
    test("x = 'abcNaNdef'.indexOf(NaN)", "x = 3");
    test("x = 'abcundefineddef'.indexOf(undefined)", "x = 3");
    test("x = 'abcnulldef'.indexOf(null)", "x = 3");
    test("x = 'abctruedef'.indexOf(true)", "x = 3");

    test_same("x = 1 .indexOf('bcd');");
    test_same("x = NaN.indexOf('bcd')");
    test("x = undefined.indexOf('bcd')", "x = (void 0).indexOf('bcd')");
    test_same("x = null.indexOf('bcd')");
    test_same("x = (!0).indexOf('bcd')");
    test_same("x = (!1).indexOf('bcd')");

    // dealing with regex or other types.
    test("x = 'abcdef/b./'.indexOf(/b./)", "x = 6");
    test("x = 'abcdef[object Object]'.indexOf({a:2})", "x = 6");
    test("x = 'abcdef1,2'.indexOf([1,2])", "x = 6");

    // Template Strings
    test("x = `abcdef`.indexOf('b')", "x = 1");
    test_same("x = `Hello ${name}`.indexOf('a')");
    test_same("x = tag `Hello ${name}`.indexOf('a')");

    // Indices count UTF-16 code units, and positions are not wrapped to 32 bits.
    test("x = 'éx'.indexOf('x')", "x = 1");
    test("x = '😀x'.indexOf('x', 1)", "x = 2");
    test("x = 'abc'.indexOf('a', 4294967296)", "x = -1");
    test("x = 'éb'.lastIndexOf('b')", "x = 1");
    test("x = 'abab'.lastIndexOf('b', NaN)", "x = 3");
}

#[test]
fn test_try_fold_array_slice() {
    test_value("[1, 2, 3].slice(0, 1)", "[1]");
    test_value("[1, 2, 3].slice()", "[1, 2, 3]");
    test_value("[1, 2, 3]['slice'](-2)", "[2, 3]");
    test_value("[1, 2, 3].slice(1.9, -1.2)", "[2]");
    test_value("[1, 2, 3].slice(-9, 9)", "[1, 2, 3]");
    test_value("[1, 2, 3].slice(2, 1)", "[]");
    test_value("[1, 2, 3].slice(1, void 0)", "[2, 3]");
    test_value("[1, 2, 3].slice(NaN, Infinity)", "[1, 2, 3]");
    test_value("[1, , 3].slice(1, 2)", "[,]");
    test_value("[1, f(), g(), 4].slice(1, 3)", "[f(), g()]");
    test_value("[1, 2, 3].slice(1).join('')", "'23'");
    test(
        "function f(a, b, c) { return [a, b, c].slice(1, 2) }",
        "function f(a, b, c) { return [b] }",
    );
    test_same_value("items.slice(1)");
    test_same_value("[1, ...items].slice(1)");
    test_same_value("[f(), 2].slice(1)");
    test_same_value("[1, f()].slice(0, 1)");
    test_same_value("[1, 2].slice(i)");
    test_same_value("[1, 2].slice(1n)");
    test_same_value("[1, 2].slice(void f())");
    test_same_value("[1, 2].slice(0, 1, f())");
    test_same_value("[1, 2].slice(...args)");
}

#[test]
fn test_try_fold_array_reverse() {
    test_value("[].reverse()", "[]");
    test_value("[1].reverse()", "[1]");
    test_value("[1, 2, 3].reverse()", "[3, 2, 1]");
    test_value("['a', -1, null, 2n].reverse()", "[2n, null, -1, 'a']");
    test_value("[[1, 2], [3, 4]].reverse()", "[[3, 4], [1, 2]]");
    test_value("[1, 2]['reverse']()", "[2, 1]");
    test_value("[1, 2, 3].reverse().join('')", "'321'");
    test_same_value("items.reverse()");
    test_same_value("[, 1].reverse()");
    test_same_value("[1, ...items].reverse()");
    test_same_value("[first(), second()].reverse()");
    test_same_value("[1, 2].reverse(f())");
}

#[test]
fn test_try_fold_array_join() {
    test_value("[].join()", "''");
    test_value("[].join(',')", "''");
    test_value("['a'].join('')", "'a'");
    test_value("['a'].join(',')", "'a'");
    test_value("['a', 'b', 'c'].join()", "'a,b,c'");
    test_value("['a', 'b', 'c'].join('')", "'abc'");
    test_value("['a', 'b', 'c'].join(',')", "'a,b,c'");
    test_value("['a', 'b'].join(undefined)", "'a,b'");
    test_value("['a', 'b'].join(null)", "'anullb'");

    // Works with numbers
    test_value("['a=', 5].join('')", "'a=5'");
    test_value("['a', '5'].join(7)", "'a75'");
    test_value("[1, 2, 3].join('-')", "'1-2-3'");
    test_value("[1,2,3].join('abcdef')", "'1abcdef2abcdef3'");
    test_value("[1,2].join()", "'1,2'");
    test_value("[[1, 2], [3, 4]].join()", "'1,2,3,4'");

    // Works on boolean
    test_value("['a=', false].join('')", "'a=false'");
    test_value("['a', '5'].join(true)", "'atrue5'");
    test_value("['a', '5'].join(false)", "'afalse5'");

    // Template strings
    test_value("[`a`, `b`, `c`].join(``)", "'abc'");
    test_value("[`a`, `b`, `c`].join('')", "'abc'");

    // Works on sparse
    test_value("[,,'a'].join(',')", "',,a'");

    // Works on nullish
    test_value("[null].join('')", "''");
    test_value("[null,undefined,''].join(',')", "',,'");
    test_value("[null,undefined,0].join(',')", "',,0'");

    // Only optimize if it's a size win.
    test_value("['a'].join('a very very very long chain')", "'a'");
    test_value(
        "['a', '5', 'c'].join('a very very very long chain')",
        "['a','5','c'].join('a very very very long chain')",
    );

    // Unsupported syntax or side effects
    test_same_value("[].join(',',2)");
    test_same_value("[].join(f)");
    test_value("[foo()].join(',')", "[foo()].join()");
    test_value("[void foo()].join(',')", "[void foo()].join()");
    test_same_value("[1].join(void foo())");
    test_same_value("[1].join(f)");
    test_same_value("[foo()].join('')");
    test_same("[foo()].join('')");
    test_same_value("[x].join();");
    test_same_value("[x,y].join();");
    test_same_value("[x,y,z].join();");
}

#[test]
fn test_partial_array_join() {
    test_value("['a', foo, 'b', 'c'].join(',')", "['a',foo,'b,c'].join()");
    test_value("[foo, 'a', 'b', 'c'].join(',')", "[foo,'a,b,c'].join()");
    test_value("['a', 'b', 'c', foo].join(',')", "['a,b,c',foo].join()");
    test_same_value("['', foo].join('-')");
    test_same_value("['', foo, ''].join()");
    test_value("['', '', foo, ''].join(',')", "[',', foo, ''].join()");
    test_value("['', '', foo, '', ''].join(',')", "[',', foo, ','].join()");
    test_value("['', '', foo, '', '', bar].join(',')", "[',', foo, ',', bar].join()");
    test_value("['a', 1, f(), 'b', 'c'].join('')", "['a1', f(), 'bc'].join('')");
    test_value(
        "['a', null, , 'b', void f(), 'c', 'd'].join('-')",
        "['a---b', void f(), 'c-d'].join('-')",
    );
    test_value("['a', 'b', ...xs, 'c', 'd'].join(undefined)", "['a,b', ...xs, 'c,d'].join()");
    test_same_value("['a', 'b', x].join(sep)");
    test_same_value("['a', 'b', x].join(void f())");
    test_same_value("['a', 'b', x].join('long')");
    test_same_value("[1, 2, x].join()");
    test_same_value(r"['a', 'b', x].join('\u2028')");
    test_value("[x, undefined, undefined, y].join()", "[x, ',', y].join()");
    test_value("['a', 'b', x, 1, 2, y, 'c', 'd'].join()", "['a,b', x, 1, 2, y, 'c,d'].join()");
}

#[test]
fn test_join_spread1() {
    test_same_value("[...foo].join('')");
    test_same_value("[...someMap.keys()].join('')");
    test_same_value("[foo, ...bar].join('')");
    test_same_value("[...foo, bar].join('')");
    test_same_value("[...foo, 'bar'].join('')");
    test_same_value("['1', ...'2', '3'].join('')");
    test_value("['1', ...['2'], '3'].join('')", "'123'");
}

#[test]
fn test_join_spread2() {
    test_value("[...foo].join(',')", "[...foo].join()");
    test_value("[...someMap.keys()].join(',')", "[...someMap.keys()].join()");
    test_value("[foo, ...bar].join(',')", "[foo, ...bar].join()");
    test_value("[...foo, bar].join(',')", "[...foo, bar].join()");
    test_value("[...foo, 'bar'].join(',')", "[...foo, 'bar'].join()");
    test_value("['1', ...'2', '3'].join(',')", "['1', ...'2', '3'].join()");
    test_value("['1', ...['2'], '3'].join(',')", "'1,2,3'");
}

#[test]
fn test_fold_string_replace() {
    test("x = 'c'.replace('c','x')", "x = 'x'");
    test("x = 'ac'.replace('c','x')", "x = 'ax'");
    test("x = 'ca'.replace('c','x')", "x = 'xa'");
    test("x = 'ac'.replace('c','xxx')", "x = 'axxx'");
    test("x = 'ca'.replace('c','xxx')", "x = 'xxxa'");
    test_same("x = 'c'.replace((foo(), 'c'), 'b')");

    test_same("x = '[object Object]'.replace({}, 'x')"); // can be folded to "x"
    test_same("x = 'a'.replace({ [Symbol.replace]() { return 'x' } }, 'c')"); // can be folded to "x"

    // only one instance replaced
    test("x = 'acaca'.replace('c','x')", "x = 'axaca'");
    test("x = 'ab'.replace('','x')", "x = 'xab'");

    test_same("'acaca'.replace(/c/,'x')"); // this will affect the global RegExp props
    test_same("'acaca'.replace(/c/g,'x')"); // this will affect the global RegExp props

    // not a literal
    test_same("x.replace('x','c')");

    test_same("x = 'Xyz'.replace('Xyz', '$$')"); // would fold to '$'
    test_same("x = 'PreXyzPost'.replace('Xyz', '$&')"); // would fold to 'PreXyzPost'
    test_same("x = 'PreXyzPost'.replace('Xyz', '$`')"); // would fold to 'PrePrePost'
    test_same("x = 'PreXyzPost'.replace('Xyz', '$\\'')"); // would fold to  'PrePostPost'
    test_same("x = 'PreXyzPostXyz'.replace('Xyz', '$\\'')"); // would fold to 'PrePostXyzPostXyz'
    test_same("x = '123'.replace('2', '$`')"); // would fold to '113'
}

#[test]
fn test_fold_string_replace_all() {
    test("x = 'abcde'.replaceAll('bcd','c')", "x = 'ace'");
    test("x = 'abcde'.replaceAll('c','xxx')", "x = 'abxxxde'");
    test("x = 'abcde'.replaceAll('xxx','c')", "x = 'abcde'");
    test("x = 'ab'.replaceAll('','x')", "x = 'xaxbx'");
    // The folded literal is longer than the call, also when concatenated.
    test_same("x = 'aaaaaaa'.replaceAll('a','aaaaaaa')");
    test_same("x = 'aaaaaaa'.replaceAll('a','aaaaaaa') + 'b'");
    test("x = typeof 'aaaaaaa'.replaceAll('a','aaaaaaa')", "x = 'string'");
    test("x = 'aaaaaaa'.replaceAll('a','aaaaaaa') === 'x'", "x = !1");
    test("'aaaaaaa'.replaceAll('a','aaaaaaa')", "");
    // The call is measured after `e` is inlined, not by the span of `e.slice(1)`.
    test(
        "function f() { const e = 'xabcdefghijklmnopqrstuvwxyz'; return e.slice(1) }",
        "function f() { let e = 'xabcdefghijklmnopqrstuvwxyz'; return 'abcdefghijklmnopqrstuvwxyz' }",
    );

    test("x = 'c_c_c'.replaceAll('c','x')", "x = 'x_x_x'");
    test("x = 'acaca'.replaceAll('c',/x/)", "x = 'a/x/a/x/a'");

    test_same("x = '[object Object]'.replaceAll({}, 'x')"); // can be folded to "x"
    test_same("x = 'a'.replaceAll({ [Symbol.replace]() { return 'x' } }, 'c')"); // can be folded to "x"

    test_same("x = 'acaca'.replaceAll(/c/,'x')"); // this should throw
    test_same("x = 'acaca'.replaceAll(/c/g,'x')"); // this will affect the global RegExp props

    // not a literal
    test_same("x.replaceAll('x','c')");

    test_same("x = 'Xyz'.replaceAll('Xyz', '$$')"); // would fold to '$'
    test_same("x = 'PreXyzPost'.replaceAll('Xyz', '$&')"); // would fold to 'PreXyzPost'
    test_same("x = 'PreXyzPost'.replaceAll('Xyz', '$`')"); // would fold to 'PrePrePost'
    test_same("x = 'PreXyzPost'.replaceAll('Xyz', '$\\'')"); // would fold to  'PrePostPost'
    test_same("x = 'PreXyzPostXyz'.replaceAll('Xyz', '$\\'')"); // would fold to 'PrePostXyzPost'
    test_same("x = '123'.replaceAll('2', '$`')"); // would fold to '113'
}

#[test]
fn test_fold_string_replace_all_empty_search_utf16() {
    test(r"x = 'a😀z'.replaceAll('', '-')", r"x = '-a-\uD83D-\uDE00-z-'");
    test(r"x = '😀😀'.replaceAll('', '-')", r"x = '-\uD83D-\uDE00-\uD83D-\uDE00-'");
    test(r"x = '😀'.replaceAll('', '😁')", r"x = '😁\uD83D😁\uDE00😁'");
    test("x = '😀'.replaceAll('', '')", "x = '😀'");
    test("x = ''.replaceAll('', '-')", "x = '-'");
    test(r"x = (() => ((p) => 'a😀z'.replaceAll('', p))('-'))()", r"x = '-a-\uD83D-\uDE00-z-'");
}

#[test]
fn test_fold_string_substr() {
    test("x = 'abcdef'.substr(2, 3)", "x = 'cde'");
    test("x = 'abcdef'.substr()", "x = 'abcdef'");
    test("x = 'abcdef'.substr(-2)", "x = 'ef'");
    test("x = 'abcdef'.substr(-10, 2)", "x = 'ab'");
    test("x = 'abcdef'.substr(4, 10)", "x = 'ef'");
    test("x = 'abcdef'.substr(7, 1)", "x = ''");
    test("x = 'abcdef'.substr(1, -2)", "x = ''");
    test("x = 'abcdef'.substr(1.9, 2.9)", "x = 'bc'");
    test("x = 'abcdef'.substr(2, void 0)", "x = 'cdef'");
    test("x = 'abcdef'.substr(2, NaN)", "x = ''");
    test("x = 'abcdef'.substr(-Infinity, Infinity)", "x = 'abcdef'");
    test("x = 'a😀b'.substr(-3, 1)", "x = '\\ud83d'");
    test_same("x = 'abc'.substr(i, 1)");
    test_same("x = 'abc'.substr(1, f())");
    test_same("x = 'abc'.substr(...a)");
    test_same("x = 'abc'.substr(1, 2, f())");
}

#[test]
fn test_fold_string_substring() {
    test("x = 'abcde'.substring(0,2)", "x = 'ab'");
    test("x = 'abcde'.substring(1,2)", "x = 'b'");
    test("x = 'abcde'.substring(2)", "x = 'cde'");
    test_same("x = 'abcde'.substring(...a, 1)");
    test_same("x = 'abcde'.substring(1, ...a)");
    test_same("x = 'abcde'.substring(a, 1)");
    test_same("x = 'abcde'.substring(1, a)");

    // we should be leaving negative, out-of-bound, and inverted indices alone for now
    test_same("x = 'abcde'.substring(-1)");
    test_same("x = 'abcde'.substring(1, -2)");
    test_same("x = 'abcde'.substring(1, 2, 3)");
    test_same("x = 'abcde'.substring(2, 0)");
    test_same("x = 'a'.substring(0, 2)");

    // Template strings
    test("x = `abcdef`.substring(0,2)", "x = 'ab'");
    test_same("x = `abcdef ${abc}`.substring(0,2)");

    // Positions count UTF-16 code units, so a boundary may split a surrogate pair.
    test("x = 'a😀b'.substring(1, 2)", "x = '\\ud83d'");
    test("x = 'é😀b'.substring(1)", "x = '😀b'");
    // An `undefined` end is not folded: its number value NaN would mean index 0.
    test_same("x = 'abc'.substring(1, void 0)");
    // A NaN start is index 0.
    test("x = 'abc'.substring(NaN, 2)", "x = 'ab'");
}

#[test]
fn test_fold_string_slice() {
    test("x = 'abcde'.slice(0,2)", "x = 'ab'");
    test("x = 'abcde'.slice(1,2)", "x = 'b'");
    test("x = 'abcde'.slice(2)", "x = 'cde'");
    // Positions count UTF-16 code units, so a boundary may split a surrogate pair.
    test("x = '😀a'.slice(1)", "x = '\\ude00a'");

    // we should be leaving negative, out-of-bound, and inverted indices alone for now
    test_same("x = 'abcde'.slice(-1)");
    test_same("x = 'abcde'.slice(1, -2)");
    test_same("x = 'abcde'.slice(1, 2, 3)");
    test_same("x = 'abcde'.slice(2, 0)");
    test_same("x = 'a'.slice(0, 2)");
    // A NaN or `undefined` end is not folded, and a NaN or `undefined` start is index 0.
    test_same("x = 'abc'.slice(1, void 0)");
    test_same("x = 'abc'.slice(0, NaN)");
    test("x = 'abc'.slice(void 0, 1)", "x = 'a'");

    // Template strings
    test("x = `abcdef`.slice(0, 2)", "x = 'ab'");
    test_same("x = `abcdef ${abc}`.slice(0,2)");
}

#[test]
fn test_fold_string_at() {
    test_value("'abc'.at()", "'a'");
    test_value("'abc'.at(1)", "'b'");
    test_value("'abc'.at(-1)", "'c'");
    test_value("'abc'.at(-3)", "'a'");
    test_value("'abc'.at('-1.9')", "'c'");
    test_value("'abc'.at(-0.5)", "'a'");
    test_value("'abc'.at(NaN)", "'a'");
    test_value("''.at(0)", "void 0");
    test_value("'abc'.at(3)", "void 0");
    test_value("'abc'.at(-4)", "void 0");
    test_value("'abc'.at(Infinity)", "void 0");
    test_value("'abc'.at(-Infinity)", "void 0");
    test_value("'😀'.at(-2)", "'\\uD83D'");
    test_value("'😀'.at(-1)", "'\\uDE00'");
    test_value("'😀'.at(2)", "void 0");
    test_value("'\\uD800x'.at(-2)", "'\\uD800'");
    test_same_value("str.at(-1)");
    test_same_value("'abc'.at(index)");
    test_same_value("'abc'.at(1n)");
    test_same_value("'abc'.at(...args)");
    test_same_value("'abc'.at(void f())");
    test_same_value("'abc'.at(0, f())");
}

#[test]
fn test_fold_string_char_at() {
    test("x = 'abcde'.charAt(0)", "x = 'a'");
    test("x = 'abcde'.charAt(1)", "x = 'b'");
    test("x = 'abcde'.charAt(2)", "x = 'c'");
    test("x = 'abcde'.charAt(3)", "x = 'd'");
    test("x = 'abcde'.charAt(4)", "x = 'e'");
    test("x = 'abcde'.charAt(5)", "x = ''");
    test("x = 'abcde'.charAt(4294967295)", "x = ''");
    test("x = 'abcde'.charAt(4294967296)", "x = ''");
    test("x = 'abcde'.charAt(-1)", "x = ''");
    test("x = 'abcde'.charAt()", "x = 'a'");
    test_same("x = 'abcde'.charAt(...foo)");
    test_same("x = 'abcde'.charAt(0, ++z)");
    test_same("x = 'abcde'.charAt(y)");
    test("x = 'abcde'.charAt(null)", "x = 'a'");
    test("x = 'abcde'.charAt(!0)", "x = 'b'");
    test("x = '\\ud834\\udd1e'.charAt(0)", "x = '\\ud834'");
    test("x = '\\ud834\\udd1e'.charAt(1)", "x = '\\udd1e'");

    // Template strings
    test("x = `abcdef`.charAt(0)", "x = 'a'");
    test_same("x = `abcdef ${abc}`.charAt(0)");
}

#[test]
fn test_fold_string_char_code_at() {
    test("x = 'abcde'.charCodeAt()", "x = 97");
    test("x = 'abcde'.charCodeAt(0)", "x = 97");
    test("x = 'abcde'.charCodeAt(1)", "x = 98");
    test("x = 'abcde'.charCodeAt(2)", "x = 99");
    test("x = 'abcde'.charCodeAt(3)", "x = 100");
    test("x = 'abcde'.charCodeAt(4)", "x = 101");
    test("x = 'abcde'.charCodeAt(5)", "x = NaN");
    test("x = 'abcde'.charCodeAt(-1)", "x = NaN");
    test_same("x = 'abcde'.charCodeAt(...foo)");
    test_same("x = 'abcde'.charCodeAt(y)");
    test("x = 'abcde'.charCodeAt()", "x = 97");
    test_same("x = 'abcde'.charCodeAt(0, ++z)");
    test_same("x = 'abcde'.charCodeAt(0, f())");
    test("x = 'abcde'.charCodeAt(null)", "x = 97");
    test("x = 'abcde'.charCodeAt(true)", "x = 98");
    test("x = '\\ud834\\udd1e'.charCodeAt(0)", "x = 55348");
    test("x = '\\ud834\\udd1e'.charCodeAt(1)", "x = 56606");
    test("x = `abcdef`.charCodeAt(0)", "x = 97");
    test_same("x = `abcdef ${abc}`.charCodeAt(0)");
}

#[test]
fn test_fold_string_code_point_at() {
    test_value("'abc'.codePointAt()", "97");
    test_value("'abc'.codePointAt('1.9')", "98");
    test_value("'abc'.codePointAt(-0.5)", "97");
    test_value("'abc'.codePointAt(NaN)", "97");
    test_value("'abc'.codePointAt(1, 2)", "98");
    test_value("''.codePointAt(0)", "void 0");
    test_value("'abc'.codePointAt(-1)", "void 0");
    test_value("'abc'.codePointAt(Infinity)", "void 0");
    test_value("'é'.codePointAt(1)", "void 0");
    test_value("'😀'.codePointAt(0)", "128512");
    test_value("'😀'.codePointAt(1)", "56832");
    test_value("'😀x'.codePointAt(2)", "120");
    test_value("'\\uD800x'.codePointAt(0)", "55296");
    test_value("'\\uDC00'.codePointAt(0)", "56320");
    test_same_value("str.codePointAt(0)");
    test_same_value("'abc'.codePointAt(y)");
    test_same_value("'abc'.codePointAt(1n)");
    test_same_value("'abc'.codePointAt(...args)");
    test_same_value("'abc'.codePointAt(void f())");
    test_same_value("'abc'.codePointAt(0, f())");
}

#[test]
fn test_fold_string_split_index() {
    test(r#"export const y = "11.14.0".split(".")[0]"#, r#"export const y = "11""#);
    test_value("'11.14.0'.split('.')[1]", "'14'");
    test_value("'a::b::'.split('::')[2]", "''");
    test_value("'abc'.split('.')[0]", "'abc'");
    test_value("'abc'.split()[0]", "'abc'");
    test_value("'a.b.c'.split('.', 2)[1]", "'b'");
    test_value("'😀'.split('')[1]", "'\\uDE00'");

    test_same_value("'a.b'.split('.')[2]");
    test_same_value("'a.b'.split('.', 1)[1]");
    test_same_value("''.split('')[0]");
    test_same_value("'a.b'.split(/\\./)[0]");
    test_same_value("'a.b'.split(sep())[0]");
    test_same_value("'a.b'.split('.', limit())[0]");
    test_same_value("'a.b'.split('.', 1, sideEffect())[0]");
    test_same_value("'a.b'.split('.')[i]");
    test_same_value("value.split('.')[0]");
    test_same_value("delete 'a.b'.split('.')[0]");
}

#[test]
#[ignore = "TODO: String.split optimization not yet implemented"]
fn test_fold_string_split() {
    // late = false;
    test("x = 'abcde'.split('foo')", "x = ['abcde']");
    test("x = 'abcde'.split()", "x = ['abcde']");
    test("x = 'abcde'.split(null)", "x = ['abcde']");
    test("x = 'a b c d e'.split(' ')", "x = ['a','b','c','d','e']");
    test("x = 'a b c d e'.split(' ', 0)", "x = []");
    test("x = 'abcde'.split('cd')", "x = ['ab','e']");
    test("x = 'a b c d e'.split(' ', 1)", "x = ['a']");
    test("x = 'a b c d e'.split(' ', 3)", "x = ['a','b','c']");
    test("x = 'a b c d e'.split(null, 1)", "x = ['a b c d e']");
    test("x = 'aaaaa'.split('a')", "x = ['', '', '', '', '', '']");
    test("x = 'xyx'.split('x')", "x = ['', 'y', '']");

    // Empty separator
    test("x = 'abcde'.split('')", "x = ['a','b','c','d','e']");
    test("x = 'abcde'.split('', 3)", "x = ['a','b','c']");

    // Empty separator AND empty string
    test("x = ''.split('')", "x = []");

    // Separator equals string
    test("x = 'aaa'.split('aaa')", "x = ['','']");
    test("x = ' '.split(' ')", "x = ['','']");

    test_same("x = 'abcde'.split(/ /)");
    test_same("x = 'abcde'.split(' ', -1)");

    // Template strings
    test_same("x = `abcdef`.split()");
    test_same("x = `abcdef ${abc}`.split()");

    // late = true;
    // test_same("x = 'a b c d e'.split(' ')");
}

#[test]
fn test_to_upper() {
    test("x = 'a'.toUpperCase()", "x = 'A'");
    test("x = 'A'.toUpperCase()", "x = 'A'");
    test("x = 'aBcDe'.toUpperCase()", "x = 'ABCDE'");

    test("x = `abc`.toUpperCase()", "x = 'ABC'");
    test_same("`a ${bc}`.toUpperCase()");

    /*
     * Make sure things aren't totally broken for non-ASCII strings, non-exhaustive.
     *
     * <p>This includes things like:
     *
     * <ul>
     *   <li>graphemes with multiple code-points
     *   <li>graphemes represented by multiple graphemes in other cases
     *   <li>graphemes whose case changes are not round-trippable
     *   <li>graphemes that change case in a position sentitive way
     * </ul>
     */
    test("x = '\u{0049}'.toUpperCase()", "x = '\u{0049}'");
    test("x = '\u{0069}'.toUpperCase()", "x = '\u{0049}'");
    test("x = '\u{0130}'.toUpperCase()", "x = '\u{0130}'");
    test("x = '\u{0131}'.toUpperCase()", "x = '\u{0049}'");
    test("x = '\u{0049}\u{0307}'.toUpperCase()", "x = '\u{0049}\u{0307}'");
    test("x = 'ß'.toUpperCase()", "x = 'SS'");
    test("x = 'SS'.toUpperCase()", "x = 'SS'");
    test("x = 'σ'.toUpperCase()", "x = 'Σ'");
    test("x = 'σς'.toUpperCase()", "x = 'ΣΣ'");
}

#[test]
fn test_to_lower() {
    test("x = 'A'.toLowerCase()", "x = 'a'");
    test("x = 'a'.toLowerCase()", "x = 'a'");
    test("x = 'aBcDe'.toLowerCase()", "x = 'abcde'");

    test("x = `ABC`.toLowerCase()", "x = 'abc'");
    test_same("`A ${BC}`.toLowerCase()");

    /*
     * Make sure things aren't totally broken for non-ASCII strings, non-exhaustive.
     *
     * <p>This includes things like:
     *
     * <ul>
     *   <li>graphemes with multiple code-points
     *   <li>graphemes with multiple representations
     *   <li>graphemes represented by multiple graphemes in other cases
     *   <li>graphemes whose case changes are not round-trippable
     *   <li>graphemes that change case in a position sentitive way
     * </ul>
     */
    test("x = '\u{0049}'.toLowerCase()", "x = '\u{0069}'");
    test("x = '\u{0069}'.toLowerCase()", "x = '\u{0069}'");
    test("x = '\u{0130}'.toLowerCase()", "x = '\u{0069}\u{0307}'");
    test("x = '\u{0131}'.toLowerCase()", "x = '\u{0131}'");
    test("x = '\u{0049}\u{0307}'.toLowerCase()", "x = '\u{0069}\u{0307}'");
    test("x = 'ß'.toLowerCase()", "x = 'ß'");
    test("x = 'SS'.toLowerCase()", "x = 'ss'");
    test("x = 'Σ'.toLowerCase()", "x = 'σ'");
    test("x = 'ΣΣ'.toLowerCase()", "x = 'σς'");
}

#[test]
fn test_fold_string_trim() {
    test("x = '  abc  '.trim()", "x = 'abc'");
    test("x = 'abc'.trim()", "x = 'abc'");
    test_same("x = 'abc'.trim(1)");

    test("x = '  abc  '.trimStart()", "x = 'abc  '");
    test("x = 'abc'.trimStart()", "x = 'abc'");
    test_same("x = 'abc'.trimStart(1)");

    test("x = '  abc  '.trimEnd()", "x = '  abc'");
    test("x = 'abc'.trimEnd()", "x = 'abc'");
    test_same("x = 'abc'.trimEnd(1)");

    // `TrimString` removes `WhiteSpace` and `LineTerminator`: U+FEFF is one, U+0085 is not
    test("x = '\\u{FEFF}a\\u{FEFF}'.trim()", "x = 'a'");
    test("x = '\\u{FEFF}a'.trimStart()", "x = 'a'");
    test("x = 'a\\u{FEFF}'.trimEnd()", "x = 'a'");
    test("x = '\\u0085a\\u0085'.trim()", "x = '\\u0085a\\u0085'");
}

#[test]
fn test_fold_math_functions_bug() {
    test_same("Math[0]()");
}

#[test]
fn test_fold_math_functions_abs() {
    test_same_value("Math.abs(Math.random())");

    test_value("Math.abs('-1')", "1");
    test_value("Math.abs(-2)", "2");
    test_value("Math.abs(null)", "0");
    test_value("Math.abs('')", "0");
    test_value("Math.abs(NaN)", "NaN");
    test_value("Math.abs(-0)", "0");
    test_value("Math.abs(-Infinity)", "1e400");
    test_value("Math.abs([])", "0");
    test_value("Math.abs([2])", "2");
    test_value("Math.abs([1,2])", "NaN");
    test_value("Math.abs({})", "NaN");
    test_value("Math.abs('string');", "NaN");
}

#[test]
fn test_fold_math_functions_imul() {
    test_same_value("Math.imul(Math.random(),2)");
    test_value("Math.imul()", "0");
    test_value("Math.imul(-1,1)", "-1");
    test_value("Math.imul(2,2)", "4");
    test_value("Math.imul(2)", "0");
    test_value("Math.imul(2,3,5)", "6");
    test_value("Math.imul(0xfffffffe, 5)", "-10");
    test_value("Math.imul(0xffffffff, 5)", "-5");
    test_value("Math.imul(0xfffffffffffff34f, 0xfffffffffff342)", "13369344");
    test_value("Math.imul(0xfffffffffffff34f, -0xfffffffffff342)", "-13369344");
    test_value("Math.imul(NaN, 2)", "0");
}

#[test]
fn test_fold_math_functions_ceil() {
    test_same_value("Math.ceil(Math.random())");

    test_value("Math.ceil(1)", "1");
    test_value("Math.ceil(1.5)", "2");
    test_value("Math.ceil(1.3)", "2");
    test_value("Math.ceil(-1.3)", "-1");
}

#[test]
fn test_fold_math_functions_floor() {
    test_same_value("Math.floor(Math.random())");

    test_value("Math.floor(1)", "1");
    test_value("Math.floor(1.5)", "1");
    test_value("Math.floor(1.3)", "1");
    test_value("Math.floor(-1.3)", "-2");
}

#[test]
fn test_fold_math_functions_fround() {
    test_same_value("Math.fround(Math.random())");

    test_value("Math.fround(NaN)", "NaN");
    test_value("Math.fround(Infinity)", "1e400");
    test_value("Math.fround(-Infinity)", "-1e400");
    test_value("Math.fround(1)", "1");
    test_value("Math.fround(0)", "0");
    test_value("Math.fround(16777217)", "16777216");
    test_value("Math.fround(16777218)", "16777218");
}

#[test]
fn test_fold_math_functions_fround_j2cl() {
    test_same_value("Math.fround(1.2)");
}

#[test]
fn test_fold_math_functions_round() {
    test_same_value("Math.round(Math.random())");
    test_value("Math.round(NaN)", "NaN");
    test_value("Math.round(3)", "3");
    test_value("Math.round(0.49999999999999994)", "0");
    test_value("Math.round(0.5)", "1");
    test_value("Math.round(-0.5)", "-0");
    test_value("Math.round(3.5)", "4");
    test_value("Math.round(-3.5)", "-3");
}

#[test]
fn test_fold_math_functions_sign() {
    test_same_value("Math.sign(Math.random())");
    test_value("Math.sign(NaN)", "NaN");
    test_value("Math.sign(0.0)", "0");
    test_value("Math.sign(-0.0)", "-0");
    test_value("Math.sign(0.01)", "1");
    test_value("Math.sign(-0.01)", "-1");
    test_value("Math.sign(3.5)", "1");
    test_value("Math.sign(-3.5)", "-1");
}

#[test]
fn test_fold_math_functions_trunc() {
    test_same_value("Math.trunc(Math.random())");
    test_value("Math.sign(NaN)", "NaN");
    test_value("Math.trunc(3.5)", "3");
    test_value("Math.trunc(-3.5)", "-3");
    test_value("Math.trunc(0.5)", "0");
    test_value("Math.trunc(-0.5)", "-0");
}

#[test]
fn test_fold_math_functions_clz32() {
    test_value("Math.clz32(0)", "32");
    test_value("Math.clz32(0.0)", "32");
    test_value("Math.clz32(-0.0)", "32");
    let mut x = 1_i64;
    for i in (0..=31).rev() {
        test_value(&format!("Math.clz32({x})"), &i.to_string());
        test_value(&format!("Math.clz32({})", 2 * x - 1), &i.to_string());
        x *= 2;
    }
    test_value("Math.clz32('52')", "26");
    test_value("Math.clz32([52])", "26");
    test_value("Math.clz32([52, 53])", "32");

    // Overflow cases
    test_value("Math.clz32(0x100000000)", "32");
    test_value("Math.clz32(0x100000001)", "31");

    // Negative cases
    test_value("Math.clz32(-1)", "0");
    test_value("Math.clz32(-2147483647)", "0");
    test_value("Math.clz32(-2147483649)", "1");

    // NaN -> 0
    test_value("Math.clz32(NaN)", "32");
    test_value("Math.clz32('foo')", "32");
    test_value("Math.clz32(Infinity)", "32");
}

#[test]
fn test_fold_math_functions_max() {
    test_same_value("Math.max(Math.random(), 1)");

    test_value("Math.max()", "-1e400");
    test_value("Math.max(0)", "0");
    test_value("Math.max(0, 1)", "1");
    test_value("Math.max(0, 1, -1, 200)", "200");
    test_value("Math.max(0, -1, -Infinity)", "0");
    test_value("Math.max(0, -1, -Infinity, NaN)", "NaN");
    test_value("Math.max(0, -0)", "0");
    test_value("Math.max(-0, 0)", "0");
    test_same_value("Math.max(...a, 1)");
}

#[test]
fn test_fold_math_functions_min() {
    test_same_value("Math.min(Math.random(), 1)");

    test_value("Math.min()", "1e400");
    test_value("Math.min(3)", "3");
    test_value("Math.min(0, 1)", "0");
    test_value("Math.min(0, 1, -1, 200)", "-1");
    test_value("Math.min(0, -1, -Infinity)", "-1e400");
    test_value("Math.min(0, -1, -Infinity, NaN)", "NaN");
    test_value("Math.min(0, -0)", "-0");
    test_value("Math.min(-0, 0)", "-0");
    test_same_value("Math.min(...a, 1)");
}

#[test]
fn test_fold_math_functions_pow() {
    test_value("Math.pow(1, 2)", "1");
    test_value("Math.pow(2, 0)", "1");
    test_value("Math.pow(2, 2)", "4");
    test_value("Math.pow(2, 32)", "2 ** 32");
    test_value("Math.pow(Infinity, 0)", "1");
    test_value("Math.pow(Infinity, 1)", "1e400");
    test_value("Math.pow('a', 33)", "NaN");
    test_value("Math.pow(2, 3)", "8");
    test_value("Math.pow(a, 3)", "a ** 3");
    test_value("Math.pow(2, b)", "2 ** b");
    test_value("Math.pow(a, b)", "a ** +b");
    test_value("Math.pow(2n, 3n)", "2n ** +3n"); // errors both before and after
    test_value("Math.pow(a + b, c)", "(a + b) ** +c");
    test_same_value("Math.pow()");
    test_same_value("Math.pow(1)");
    test_same_value("Math.pow(...a, 1)");
    test_same_value("Math.pow(1, ...a)");
    test_same_value("Math.pow(1, 2, 3)");
    test_target("v = Math.pow(2, 3)", "v = Math.pow(2, 3)", "chrome51");
    test_same_value(" Unknown.pow(1, 2)");
}

#[test]
fn test_fold_math_functions_sqrt() {
    test_same_value("Math.sqrt()"); // NaN
    test_same_value("Math.sqrt(1, 2)");
    test_same_value("Math.sqrt(...a)");
    test_same_value("Math.sqrt(a)"); // a maybe -0
    test_same_value("Math.sqrt(2n)");
    test_value("Math.sqrt(Infinity)", "1e400");
    test_value("Math.sqrt(NaN)", "NaN");
    test_value("Math.sqrt(0)", "0");
    test_value("Math.sqrt(-0)", "-0");
    test_value("Math.sqrt(-1)", "NaN");
    test_value("Math.sqrt(-Infinity)", "NaN");
    test_value("Math.sqrt(1)", "1");
    test_value("Math.sqrt(4)", "2");
    test_same_value("Math.sqrt(2)");
    test_same_value("Unknown.sqrt(1)");
}

#[test]
fn test_fold_math_functions_cbrt() {
    test_same_value("Math.cbrt()"); // NaN
    test_same_value("Math.cbrt(1, 2)");
    test_same_value("Math.cbrt(...a)");
    test_same_value("Math.cbrt(a)");
    test_value("Math.cbrt(0)", "0");
    test_value("Math.cbrt(1)", "1");
    test_value("Math.cbrt(8)", "2");
    test_value("Math.cbrt(-0)", "-0");
    test_value("Math.cbrt(125)", "5");
    test_same_value("Math.cbrt(125.00000000000003)");
    test_same_value("Math.cbrt(-2196.9999999999995)");
    test_same_value("Math.cbrt(1e270)");
    test_same_value("Math.cbrt(2)");
    test_same_value("Unknown.cbrt(1)");
    // unlike `Math.sqrt`, `Math.cbrt` of a negative number is not NaN
    test_value("Math.cbrt(-1)", "-1");
    test_value("Math.cbrt(-8)", "-2");
    test_value("Math.cbrt(-Infinity)", "-1e400");
    test_value("Math.cbrt(NaN)", "NaN");
    test_value("Math.cbrt(Infinity)", "1e400");
    test_same_value("Math.cbrt(-2)");
}

#[test]
fn test_fold_number_functions_is_safe_integer() {
    test_value("Number.isSafeInteger(1)", "!0");
    test_value("Number.isSafeInteger(1.5)", "!1");
    test_value("Number.isSafeInteger(9007199254740991)", "!0");
    test_value("Number.isSafeInteger(9007199254740992)", "!1");
    test_value("Number.isSafeInteger(-9007199254740991)", "!0");
    test_value("Number.isSafeInteger(-9007199254740992)", "!1");
    test_value("Number.isSafeInteger(-Infinity)", "!1");
    test_value("Number.isSafeInteger(Infinity)", "!1");
    test_value("Number.isSafeInteger(NaN)", "!1");
    // a fractional part smaller than `f64::EPSILON` is still not an integer
    test_value("Number.isSafeInteger(5e-324)", "!1");
    test_value("Number.isSafeInteger(-1e-20)", "!1");
}

#[test]
fn test_fold_number_functions_is_integer() {
    test_value("Number.isInteger(1)", "!0");
    test_value("Number.isInteger(1.5)", "!1");
    test_value("Number.isInteger(1e300)", "!0");
    test_value("Number.isInteger(5e-324)", "!1");
    test_value("Number.isInteger(1e-300)", "!1");
    test_value("Number.isInteger(-Infinity)", "!1");
    test_value("Number.isInteger(Infinity)", "!1");
    test_value("Number.isInteger(NaN)", "!1");
}

#[test]
fn test_fold_number_functions_is_finite() {
    test_value("Number.isFinite(1)", "!0");
    test_value("Number.isFinite(1.5)", "!0");
    test_value("Number.isFinite(NaN)", "!1");
    test_value("Number.isFinite(Infinity)", "!1");
    test_value("Number.isFinite(-Infinity)", "!1");
    test_same_value("Number.isFinite('a')");
}

#[test]
fn test_fold_number_functions_is_nan() {
    test_value("Number.isNaN(1)", "!1");
    test_value("Number.isNaN(1.5)", "!1");
    test_value("Number.isNaN(NaN)", "!0");
    test_value("Number.isNaN(Infinity)", "!1");
    test_value("Number.isNaN(-Infinity)", "!1");
    test_same_value("Number.isNaN('a')");
    // unknown function may have side effects
    test_same_value("Number.isNaN(+(void unknown()))");
}

#[test]
fn test_fold_parse_numbers() {
    test("x = parseInt('123')", "x = 123");
    test("x = parseInt(`123`)", "x = 123");
    test("x = parseInt(` 123`)", "x = 123");
    test_same("x = parseInt(`12 ${a}`)");
    test("x = parseFloat('1.23')", "x = 1.23");
    test("x = parseFloat(`1.23`)", "x = 1.23");
    test_same("x = parseFloat(`1.${a}`)");

    test("x = parseInt('123')", "x = 123");
    test("x = parseInt(' 123')", "x = 123");
    test("x = parseInt('123', 10)", "x = 123");
    test("x = parseInt('0xA')", "x = 10");
    test("x = parseInt('0xA', 16)", "x = 10");
    test("x = parseInt('07', 8)", "x = 7");
    test("x = parseInt('08')", "x = 8");
    test("x = parseInt('0')", "x = 0");
    test("x = parseInt('-0')", "x = -0");
    test("x = parseFloat('0')", "x = 0");
    test("x = parseFloat('1.23')", "x = 1.23");
    test("x = parseFloat('-1.23')", "x = -1.23");
    test("x = parseFloat('1.2300')", "x = 1.23");
    test("x = parseFloat(' 0.3333')", "x = 0.3333");
    test("x = parseFloat('0100')", "x = 100");
    test("x = parseFloat('0100.000')", "x = 100");

    // Mozilla Dev Center test cases
    test("x = parseInt(' 0xF', 16)", "x = 15");
    test("x = parseInt(' F', 16)", "x = 15");
    test("x = parseInt('17', 8)", "x = 15");
    test("x = parseInt('015', 10)", "x = 15");
    test("x = parseInt('1111', 2)", "x = 15");
    test_same("x = parseInt('12', 13)");
    test("x = parseInt(15.99, 10)", "x = 15");
    test("x = parseInt(-15.99, 10)", "x = -15");
    test("x = parseInt('-15.99', 10)", "x = -15");
    test("x = parseFloat('3.14')", "x = 3.14");
    test("x = parseFloat(3.14)", "x = 3.14");
    test("x = parseFloat(-3.14)", "x = -3.14");
    test("x = parseFloat('-3.14')", "x = -3.14");
    test("x = parseFloat('-0')", "x = -0");

    test("x = parseInt('FXX123', 16)", "x = 15"); // Parses 'F' (15 in hex)
    test("x = parseInt('15*3', 10)", "x = 15"); // Parses '15', stops at '*'
    test("x = parseInt('15e2', 10)", "x = 15"); // Parses '15', stops at 'e'
    test("x = parseInt('15px', 10)", "x = 15"); // Parses '15', stops at 'p'
    test("x = parseInt('-0x08')", "x = -8");
    test("x = parseInt('1', -1)", "x = NaN");
    test("x = parseFloat('3.14more non-digit characters')", "x = 3.14"); // Parses '3.14', stops at 'm'
    test("x = parseFloat('314e-2')", "x = 3.14");
    test("x = parseFloat('0.0314E+2')", "x = 3.14");
    test("x = parseFloat('3.333333333333333333333333')", "x = 3.3333333333333335");

    test("x = parseInt('0xa', 10)", "x = 0"); // Parses '0' in base 10, stops at 'x'
    test("x = parseInt('')", "x = NaN");
}

#[test]
fn test_fold_parse_float_numeric_separators() {
    test("x = parseFloat('1_2')", "x = 1");
    test("x = parseFloat('-1_2')", "x = -1");
    test("x = parseFloat('-0_1')", "x = -0");
    test("x = parseFloat('1_')", "x = 1");
    test("x = parseFloat('1__2')", "x = 1");
    test("x = parseFloat('1_é')", "x = 1");
    test("x = parseFloat('1_.2')", "x = 1");
    test("x = parseFloat('1.2_3')", "x = 1.2");
    test("x = parseFloat('.1_2')", "x = 0.1");
    test("x = parseFloat('1._2')", "x = 1");
    test("x = parseFloat('1.2_e3')", "x = 1.2");
    test("x = parseFloat('1e_2')", "x = 1");
    test("x = parseFloat('1e+_2')", "x = 1");
    test("x = parseFloat('1e-_2')", "x = 1");
    test("x = parseFloat('1e2_3')", "x = 100");
    test("x = parseFloat('1e+2_3')", "x = 100");
    test("x = parseFloat('1e-2_3')", "x = 0.01");
    test("x = parseFloat('1.2e3_4')", "x = 1200");
    test("x = parseFloat('_1')", "x = NaN");
    test("x = parseFloat('+_1')", "x = NaN");
    test("x = parseFloat('._1')", "x = NaN");
}

#[test]
fn test_fold_parse_float_exponent_after_decimal_point() {
    test("x = parseFloat('1.e2')", "x = 100");
    test("x = parseFloat('+1.E2')", "x = 100");
    test("x = parseFloat('1.e+2')", "x = 100");
    test("x = parseFloat('1.e-2')", "x = 0.01");
    test("x = parseFloat('-1.e2')", "x = -100");
    test("x = parseFloat('-0.e2')", "x = -0");
    test("x = parseFloat('1.e2é')", "x = 100");
    test("x = parseFloat('1.e2_3')", "x = 100");
    test("x = parseFloat('1.e_2')", "x = 1");
    test("x = parseFloat('1.e+_2')", "x = 1");
    test("x = parseFloat('1.e')", "x = 1");
    test("x = parseFloat('1.e+')", "x = 1");
    test("x = parseFloat('1.e-')", "x = 1");
    test("x = parseFloat('1.')", "x = 1");
    test("x = parseFloat('1..e2')", "x = 1");
    test("x = parseFloat('.e2')", "x = NaN");
}

#[test]
fn test_fold_parse_octal_numbers() {
    test("x = parseInt('021', 8)", "x = 17");
    test("x = parseInt('-021', 8)", "x = -17");
}

#[test]
fn test_fold_parse_numbers_additional() {
    test_value("parseInt('+1')", "1");
    test_value("parseFloat('+1')", "1");
    test_value("parseInt('10', 0)", "10");
    test_value("parseInt('0x10', 16)", "16");
    test_value("parseInt('')", "NaN");
    test_value("parseInt(' ')", "NaN");
    test_value("parseInt('abc')", "NaN");
    test_value("parseFloat('')", "NaN");
    test_value("parseFloat(' ')", "NaN");
    test_value("parseFloat('abc')", "NaN");
    test_value("parseFloat('Infinity')", "1e400");
    test_value("parseFloat('-Infinity')", "-1e400");
    // `TrimString` removes `WhiteSpace` and `LineTerminator`: U+FEFF is one, U+0085 is not
    test_value("parseFloat('\\u{FEFF}7')", "7");
    test_value("parseInt('\\u{FEFF}7')", "7");
    test_value("parseFloat('\\u00857')", "NaN");
    test_value("parseInt('\\u00857')", "NaN");
    test_value("parseFloat('+Infinity')", "1e400");
    test_same_value("parseInt(unknown)");
    test_same_value("parseInt((foo, '0'))"); // foo may have side effects
    test_same_value("parseFloat(unknown)");
    test_same_value("parseFloat((foo, '0'))"); // foo may have side effects
}

#[test]
#[ignore = "TODO: String charAt replacement optimization not yet implemented"]
fn test_replace_with_char_at() {
    // enableTypeCheck();
    // replaceTypesWithColors();
    // disableCompareJsDoc();

    fold_string_typed("a.substring(0, 1)", "a.charAt(0)");
    test_same_string_typed("a.substring(-4, -3)");
    test_same_string_typed("a.substring(i, j + 1)");
    test_same_string_typed("a.substring(i, i + 1)");
    test_same_string_typed("a.substring(1, 2, 3)");
    test_same_string_typed("a.substring()");
    test_same_string_typed("a.substring(1)");
    test_same_string_typed("a.substring(1, 3, 4)");
    test_same_string_typed("a.substring(-1, 3)");
    test_same_string_typed("a.substring(2, 1)");
    test_same_string_typed("a.substring(3, 1)");

    fold_string_typed("a.slice(4, 5)", "a.charAt(4)");
    test_same_string_typed("a.slice(-2, -1)");
    fold_string_typed("var /** number */ i; a.slice(0, 1)", "var /** number */ i; a.charAt(0)");
    test_same_string_typed("a.slice(i, j + 1)");
    test_same_string_typed("a.slice(i, i + 1)");
    test_same_string_typed("a.slice(1, 2, 3)");
    test_same_string_typed("a.slice()");
    test_same_string_typed("a.slice(1)");
    test_same_string_typed("a.slice(1, 3, 4)");
    test_same_string_typed("a.slice(-1, 3)");
    test_same_string_typed("a.slice(2, 1)");
    test_same_string_typed("a.slice(3, 1)");

    // enableTypeCheck();

    test_same("function f(/** ? */ a) { a.substring(0, 1); }");
    // test_same(lines(
    //     "/** @constructor */ function A() {};",
    //     "A.prototype.substring = function(begin, end) {};",
    //     "function f(/** !A */ a) { a.substring(0, 1); }",
    // ));
    // test_same(lines(
    //     "/** @constructor */ function A() {};",
    //     "A.prototype.slice = function(begin, end) {};",
    //     "function f(/** !A */ a) { a.slice(0, 1); }",
    // ));

    // useTypes = false;
    test_same_string_typed("a.substring(0, 1)");
    test_same_string_typed("''.substring(i, i + 1)");
}

#[test]
fn test_fold_concat_chaining() {
    // array
    test("x = [1,2].concat(1).concat(2,['abc']).concat('abc')", "x = [1,2,1,2,'abc','abc']");
    test("x = [].concat(['abc']).concat(1).concat([2,3])", "x = ['abc',1,2,3]");
    test("x = [].concat(1).concat(2).join(',')", "x = '1,2'");

    test("var x, y; [1].concat(x).concat(y)", "var x, y; [1].concat(x, y)");
    test("var y; [1].concat(x).concat(y)", "var y; [1].concat(x, y)"); // x might have a getter that updates y, but that side effect is preserved correctly
    test("var x; [1].concat(x.a).concat(x)", "var x; [1].concat(x.a, x)"); // x.a might have a getter that updates x, but that side effect is preserved correctly
    test_same("x = [].map(a => a + 1).concat(1)");
    // Merging would read `arr` after `arr.pop()` runs.
    test_same("function f(arr) { return [].concat(arr).concat(arr.pop()) }");
    test(
        "function f(arr) { return [].concat(1).concat(arr).concat(arr.pop()) }",
        "function f(arr) { return [1].concat(arr).concat(arr.pop()) }",
    );
    // The innermost call still folds its leading literals into the array it is called on.
    test(
        "function f(arr) { return [1].concat(1, [2], arr).concat(arr.pop()) }",
        "function f(arr) { return [1, 1, 2].concat(arr).concat(arr.pop()) }",
    );
    test(
        "function f(arr) { return [].concat(1, arr).concat(2).concat(arr.pop()) }",
        "function f(arr) { return [1].concat(arr).concat(2).concat(arr.pop()) }",
    );
    test_same("x = [].concat(a).concat(b)"); // reading the global `b` may run a getter
    test_same(
        "let n = 0, a = []; Object.defineProperty(a, 0, { get() { return ++n } }), log([].concat(a).concat(n))",
    );
    test_same("import { n } from 'm'; log([].concat(a).concat([n]))");
    test(
        "function f(a, n) { return [].concat(a).concat(n) }",
        "function f(a, n) { return [].concat(a, n) }",
    );
    // A spread runs an iterator, and the values it passes are read later.
    test_same("function f(arr) { return [].concat(arr).concat(...arr) }");
    test_same("function f(arr) { return [].concat(...arr).concat(arr.pop()) }");
    // Primitives and array literals have no elements that a later argument can change.
    test("var y; x = [].concat(1).concat(y, f())", "var y; x = [1].concat(y, f())");
    test(
        "function f(a) { return [].concat([a]).concat(a.pop()) }",
        "function f(a) { return [a].concat(a.pop()) }",
    );
    // The read and the side effect are in the same call, so merging keeps their order.
    test(
        "function f(arr) { return [].concat(arr, arr.pop()).concat(1) }",
        "function f(arr) { return [].concat(arr, arr.pop(), 1) }",
    );

    // string
    test("x = '1'.concat(1).concat(2,['abc']).concat('abc')", "x = '112abcabc'");
    test("x = ''.concat(['abc']).concat(1).concat([2,3])", "x = 'abc12,3'");
    test("x = ''.concat(1)", "x = '1'");
    test("x = ''.concat('a', ' ').concat('b').split(/[\\s\\n]+/)", "x = 'a b'.split(/[\\s\\n]+/)");
    test_same("x = ''.split().concat(1)");

    test("var x, y; v = ''.concat(x).concat(y)", "var x, y; v = `${x}${y}`");
    test("var y; v = ''.concat(x).concat(y)", "var y; v = `${x}${y}`"); // x might have a getter that updates y, but that side effect is preserved correctly
    test("var x; v = ''.concat(x.a).concat(x)", "var x; v = `${x.a}${x}`"); // x.a might have a getter that updates x, but that side effect is preserved correctly

    // other
    test("x = []['concat'](1)", "x = [1]");
    test("x = ''['concat'](1)", "x = '1'");
    test_same("x = obj.concat([1,2]).concat(1)");
}

#[test]
fn test_add_template_literal() {
    test("x = '$' + `{${x}}`", "x = `$\\{${x}}`");
    test("x = `{${x}}` + '$'", "x = `{${x}}$`");
    test("x = `$` + `{${x}}`", "x = `$\\{${x}}`");
    test("x = `{${x}}` + `$`", "x = `{${x}}$`");
    // `\r` must be escaped, otherwise the parser would normalize a literal CR
    // in template raw to `\n` on re-parse, changing the cooked value.
    test_value("'\\r' + `${x}`", "`\\r${x}`");
    test_value("'\\r\\n' + `${x}`", "`\\r\n${x}`");
    test_value("'\\r\\rfoo' + `${x}`", "`\\r\\rfoo${x}`");
}

#[test]
fn test_remove_array_literal_from_front_of_concat() {
    test("x = [].concat([1,2,3],1)", "x = [1,2,3,1]");

    test_same("[1,2,3].concat(foo())");
    // Call method with the same name as Array.prototype.concat
    test_same("obj.concat([1,2,3])");

    test("x = [].concat(1,[1,2,3])", "x = [1,1,2,3]");
    test("x = [].concat(1)", "x = [1]");
    test("x = [].concat([1])", "x = [1]");

    // Chained folding of empty array lit
    test("x = [].concat([], [1,2,3], [4])", "x = [1,2,3,4]");
    test("x = [].concat([]).concat([1]).concat([2,3])", "x = [1,2,3]");

    test("x = [].concat(1, x)", "x = [1].concat(x)"); // x might be an array or an object with `Symbol.isConcatSpreadable`
    test("x = [].concat(1, ...x)", "x = [1].concat(...x)");
    test_same("x = [].concat(x, 1)");
}

#[test]
fn test_array_of_spread() {
    // Here, since our tests are fully opened, the dce may automatically optimize it into a simple array, instead of simply substitute the function call.
    test("x = Array.of(...['a', 'b', 'c'])", "x = ['a', 'b', 'c']");
    test("x = Array.of(...['a', 'b', 'c',])", "x = ['a', 'b', 'c']");
    test("x = Array.of(...['a'], ...['b', 'c'])", "x = ['a', 'b', 'c']");
    test("x = Array.of('a', ...['b', 'c'])", "x = ['a', 'b', 'c']");
    test("x = Array.of('a', ...['b', 'c'])", "x = ['a', 'b', 'c']");
}

#[test]
fn test_array_of_no_spread() {
    test("x = Array.of('a', 'b', 'c')", "x = ['a', 'b', 'c']");
    test("x = Array.of('a', ['b', 'c'])", "x = ['a', ['b', 'c']]");
    test("x = Array.of('a', ['b', 'c'],)", "x = ['a', ['b', 'c']]");
}

#[test]
fn test_array_of_no_args() {
    test("x = Array.of()", "x = []");
}

#[test]
fn test_array_of_no_change() {
    test_same("x = Array.of.apply(window, ['a', 'b', 'c'])");
    test_same("x = ['a', 'b', 'c']");
    test_same("x = [Array.of, 'a', 'b', 'c']");
    test_same("function f(Array) { return Array.of(1, 2) }");
}

#[test]
fn test_fold_array_bug() {
    test_same("Array[123]()");
}

fn test_same_string_typed(js: &str) {
    fold_string_typed(js, js);
}

fn fold_string_typed(js: &str, expected: &str) {
    let left = "function f(/** string */ a) {".to_string() + js + "}";
    let right = "function f(/** string */ a) {".to_string() + expected + "}";
    test(left.as_str(), right.as_str());
}

#[test]
fn test_fold_string_from_char_code() {
    test("x = String.fromCharCode()", "x = ''");
    test("x = String.fromCharCode(0)", "x = '\\0'");
    test("x = String.fromCharCode(120)", "x = 'x'");
    test("x = String.fromCharCode(120, 121)", "x = 'xy'");
    test("x = String.fromCharCode(55358, 56768)", "x = '\u{1F9C0}'");
    test("x = String.fromCharCode(55296)", "x = '\\ud800'");
    test("x = String.fromCharCode(0x10000)", "x = '\\0'");
    test("x = String.fromCharCode(0x10078, 0x10079)", "x = 'xy'");
    test("x = String.fromCharCode(0x1_0000_FFFF)", "x = '\u{ffff}'");
    test("x = String.fromCharCode(NaN)", "x = '\\0'");
    test("x = String.fromCharCode(-Infinity)", "x = '\\0'");
    test("x = String.fromCharCode(Infinity)", "x = '\\0'");
    test("x = String.fromCharCode(null)", "x = '\\0'");
    test("x = String.fromCharCode(undefined)", "x = '\\0'");
    test("x = String.fromCharCode('123')", "x = '{'");
    test_same("String.fromCharCode(x)");
    test("x = String.fromCharCode('x')", "x = '\\0'");
    test("x = String.fromCharCode('0.5')", "x = '\\0'");

    test_same("x = Unknown.fromCharCode('0.5')");
}

#[test]
fn test_fold_string_from_code_point() {
    test("x = String.fromCodePoint()", "x = ''");
    test("x = String.fromCodePoint(97)", "x = 'a'");
    test("x = String.fromCodePoint('97', 0x1F9C0, 0x10FFFF)", "x = 'a\u{1F9C0}\u{10FFFF}'");
    test("x = String.fromCodePoint(-0)", "x = '\\0'");
    test("x = String.fromCodePoint(0xD800)", "x = '\\ud800'");
    test("x = String.fromCodePoint(0xD83E, 0xDDC0)", "x = '\u{1F9C0}'");

    test_same("x = String.fromCodePoint(97, -1)");
    test_same("x = String.fromCodePoint(1.5)");
    test_same("x = String.fromCodePoint(0x110000)");
    test_same("x = String.fromCodePoint(NaN)");
    test_same("x = String.fromCodePoint(97n)");
    test_same("x = String.fromCodePoint(...args)");
    test_same("x = String.fromCodePoint((foo(), 97))");
    test_same("function f(String) { return String.fromCodePoint(97) }");
}

#[test]
fn string_concat_preserves_coercion_order() {
    test_same(r#"x = "\uD800".concat(a, b())"#);
    test_same(r#"x = "\uD800".concat(a, b()).concat("tail")"#);
    // A primitive cannot observe a later argument's mutation through coercion.
    test(r#"x = "\uD800".concat(1, b())"#, r"x = `\ud8001${b()}`");
    // A local parameter read can cross an earlier coercion.
    test(
        r#"function f(a) { return "\uD800".concat(b(), a) }"#,
        r"function f(a) { return `\ud800${b()}${a}` }",
    );
    test(
        r#"function f(a, b) { return "\uD800".concat(a, b) }"#,
        r"function f(a, b) { return `\ud800${a}${b}` }",
    );
}

#[test]
fn string_concat_chains_preserve_call_boundaries() {
    test(
        r#"x = "translate(".concat(origin.x, ", ").concat(origin.y, ")")"#,
        "x = `translate(${origin.x}, ${origin.y})`",
    );
    test(r#"x = "\uD800".concat(a).concat(b())"#, r"x = `\ud800${a}${b()}`");
    // A template must preserve the argument/coercion order within every call too.
    test_same(r#"x = "\uD800".concat(a, b()).concat(c)"#);
    test_same(r#"x = "\uD800".concat(a).concat(b, c())"#);
    test_same(r#"x = "\uD800".concat(...a).concat(b())"#);
    // When flattening is unsafe, compare against the cost of the whole chain.
    test(
        "function f(a,b,c,d,e) { return ''.concat(a).concat(b()).concat(c).concat(d).concat(e) }",
        "function f(a,b,c,d,e) { return `${a}${b()}${c}${d}${e}` }",
    );
    // A single flattened call is still shorter when all arguments are local reads.
    test(
        "function f(a,b,c,d,e) { return ''.concat(a).concat(b).concat(c).concat(d).concat(e) }",
        "function f(a,b,c,d,e) { return ''.concat(a,b,c,d,e) }",
    );
    test_target("x = ''.concat(a).concat(b())", "x = ''.concat(a).concat(b())", "chrome40");
}

#[test]
fn test_fold_string_concat() {
    // A lone surrogate is kept as an escape in the template's raw text.
    test_same(r#"x = "\uD800".concat(a, b)"#);
    test(r#"x = "\uD83D".concat(a, "\uDE00")"#, "x = `\\ud83d${a}\\ude00`");
    test(r#"x = "\uD83D".concat("\uDE00", a)"#, "x = `\u{1F600}${a}`");
    test_same("x = ''.concat()");
    // Unresolved reads can invoke a global getter or throw, so they cannot cross coercion.
    test_same("x = ''.concat(a, b)");
    test_same("x = ''.concat(a, b, c)");
    test_same("x = ''.concat(a, b, c, d)");
    test_same("x = ''.concat(a, b, c, d, e)");
    test("x = ''.concat('a')", "x = 'a'");
    test("x = ''.concat('a', 'b')", "x = 'ab'");
    test("x = ''.concat('a', 'b', 'c')", "x = 'abc'");
    test("x = ''.concat('a', 'b', 'c', 'd')", "x = 'abcd'");
    test("x = ''.concat('a', 'b', 'c', 'd', 'e')", "x = 'abcde'");
    test("x = ''.concat(a, 'b')", "x = `${a}b`");
    test("x = ''.concat('a', b)", "x = `a${b}`");
    test_same("x = ''.concat(a, 'b', c)");
    test("x = ''.concat('a', b, 'c')", "x = `a${b}c`");
    test_same(
        "x = ''.concat('a', b, 'c', d, 'e', f, 'g', h, 'i', j, 'k', l, 'm', n, 'o', p, 'q', r, 's', t)",
    );
    test("x = ''.concat(a, 1)", "x = `${a}1`");

    test("x = '\\\\s'.concat(a)", "x = `\\\\s${a}`");
    test("x = '`'.concat(a)", "x = `\\`${a}`");
    test("x = '${'.concat(a)", "x = `\\${${a}`");
}

#[test]
fn test_to_string() {
    test("x = false['toString']()", "x = 'false';");
    test("x = false.toString()", "x = 'false';");
    test("x = true.toString()", "x = 'true';");
    test("x = (!0).toString()", "x = 'true';");
    test("x = (!1).toString()", "x = 'false';");
    test("x = 'xy'.toString()", "x = 'xy';");
    test("x = 0 .toString()", "x = '0';");
    test("x = 123 .toString()", "x = '123';");
    test("x = NaN.toString()", "x = 'NaN';");
    test("x = NaN.toString(2)", "x = 'NaN';");
    test("x = Infinity.toString()", "x = 'Infinity';");
    test("x = Infinity.toString(2)", "x = 'Infinity';");
    test("x = (-Infinity).toString(2)", "x = '-Infinity';");
    test("x = 1n.toString()", "x = '1'");
    test_same("254n.toString(16);"); // unimplemented
    test("console.log(/x/ig.toString())", "console.log('/x/gi')");
    test(r"console.log(/a\\b/ig.toString())", r"console.log('/a\\\\b/gi')");
    test(r"console.log(/a\/b/yvsmigd.toString())", r"console.log('/a\\/b/dgimsvy')");
    test_same("null.toString()"); // type error
    test_same("x = (f(), 5).toString()");
    test(
        "async function t(p) { x = (await p, 5).toString(); } t(p)",
        "(async function(p) { x = (await p, 5).toString(); })(p);",
    );

    test("x = 100 .toString(0)", "x = 100 .toString(0)");
    test("x = 100 .toString(1)", "x = 100 .toString(1)");
    test("x = 100 .toString(2)", "x = '1100100'");
    test("x = 100 .toString(5)", "x = '400'");
    test("x = 100 .toString(8)", "x = '144'");
    test("x = 100 .toString(13)", "x = '79'");
    test("x = 100 .toString(16)", "x = '64'");
    test("x = 10000 .toString(19)", "x = '18d6'");
    test("x = 10000 .toString(23)", "x = 'iki'");
    test("x = 1000000 .toString(29)", "x = '1c01m'");
    test("x = 1000000 .toString(31)", "x = '12hi2'");
    test("x = 1000000 .toString(36)", "x = 'lfls'");
    test("x = 0 .toString(36)", "x = '0'");
    test("x = 0.5.toString()", "x = '0.5'");

    test("false.toString(b)", "(!1).toString(b)");
    test("true.toString(b)", "(!0).toString(b)");
    test("'xy'.toString(b)", "'xy'.toString(b)");
    test("123 .toString(b)", "123 .toString(b)");
    test("1e99.toString(b)", "1e99.toString(b)");
    test("/./.toString(b)", "/./.toString(b)");
}

#[test]
fn test_number_constants() {
    test("v = Number.POSITIVE_INFINITY", "v = 1e400");
    test("v = Number.NEGATIVE_INFINITY", "v = -1e400");
    test("v = Number.NaN", "v = NaN");
    test("v = Number.MAX_SAFE_INTEGER", "v = 2**53-1");
    test("v = Number.MIN_SAFE_INTEGER", "v = -(2**53-1)");
    test("v = Number.EPSILON", "v = 2**-52");

    test_same("Number.POSITIVE_INFINITY = 1");
    test_same("Number.NEGATIVE_INFINITY = 1");
    test_same("Number.NaN = 1");
    test_same("Number.MAX_SAFE_INTEGER = 1");
    test_same("Number.MIN_SAFE_INTEGER = 1");
    test_same("Number.EPSILON = 1");

    test_target("v = Number.MAX_SAFE_INTEGER", "v = 9007199254740991", "chrome51");
    test_target("v = Number.MIN_SAFE_INTEGER", "v = -9007199254740991", "chrome51");
    test_target("v = Number.EPSILON", "v = Number.EPSILON", "chrome51");
}

#[test]
fn test_fold_object_property_access() {
    test_value("({foo: 'foo'}).foo", "'foo'");
    test_value("({a: 1, 'b-c': 2})['b-c']", "2");
    test_value("({1: 'one'})[1]", "'one'");
    test_value("({a: 1, a: 2}).a", "2");
    test_value("({a: {b: 3}}).a.b", "3");
    test_value("({a: f(), b: () => unused}).a", "f()");
    test_value("({a: 1})?.a", "1");
    test_value("({a}).a", "a");

    test_same_value("({a: 1}).missing");
    test_same_value("({__proto__: null}).__proto__");
    test_same_value("({get a() { return 1 }}).a");
    test_same_value("({a: 1, set a(v) {}}).a");
    test_same_value("({a() { return this }}).a");
    test_same_value("({a: () => 1}).a");
    test_same_value("({a: 1, ...obj}).a");
    test_same_value("({a: 1, [key]: 2}).a");
    test_same_value("({a: 1})[key]");
    test_same_value("({a: f(), a: 2}).a");
    test_same_value("({a: 1, b: f()}).a");
    test_same_value("({a: f}).a()");
    test_same_value("({a: f}).a?.()");
    test_same_value("({a: f}).a`text`");
    test_same_value("typeof ({a: missing}).a");
    test_same_value("delete ({a: obj.x}).a");
    test_same("({a: obj.x}).a = 1");
    test_same_value("({a: obj.x}).a++");
}

#[test]
fn test_fold_integer_index_access() {
    // An index past the end reads `String.prototype`, which has no index properties.
    test("v = ''[0]", "v = void 0");
    test_same("v = 'a'[-1]");
    test_same("v = 'a'[0.3]");
    test("v = 'a'[0]", "v = 'a'");
    test("v = 'a'[1]", "v = void 0");
    test("v = 'a'['1']", "v = void 0");
    test_same("v = 'a'['01']");
    test("v = 'あ'[0]", "v = 'あ'");
    test("v = 'あ'[1]", "v = void 0");
    test("v = 'é'[1]", "v = void 0");
    test("v = '😀'[0]", "v = '\\uD83D'");
    test("v = '😀'[1]", "v = '\\uDE00'");
    test("v = '😀'[2]", "v = void 0");
    test("v = '😀x'[2]", "v = 'x'");
    test_same("v = '😀'[0.5]");
    test_same("v = '😀'['01']");
    test_value("'😀'[1n]", "'\\uDE00'");
    test("v = 'a\\uD800b'[0]", "v = 'a'");
    test("v = 'b1$\\uD800'[1]", "v = '1'");
    test("v = 'a\\uD800b'[1]", "v = '\\uD800'");
    test("v = '\\uD800😀'[1]", "v = '\\uD83D'");
    test("v = '\\uD800😀'[2]", "v = '\\uDE00'");
    test("v = '😀\\uD800'[2]", "v = '\\uD800'");
    test("v = '\\uDC00'[0]", "v = '\\uDC00'");
    test("v = 'a\\uD800b'[3]", "v = void 0");
    test_same("v = 'a'[1]()");
    test_same("v = (foo(), 'a')[1]"); // can be fold into `v = (foo(), 'a')`

    test_same("v = [][0]");
    test_same("v = [1][-1]");
    test_same("v = [1][0.3]");
    test("v = [1][0]", "v = 1");
    test_same("v = [1][1]");
    test("v = [,][0]", "v = void 0");
    // test("v = [...'a'][0]", "v = 'a'");
    test_same("v = [...'a'][1]");
    // test("v = [...'😀'][0]", "v = '😀'");
    // test_same("v = [...'😀'][1]");
    test_same("v = [...a, 1][1]");
    test_same("v = [1, ...a][0]");
    test("v = [1, ...[1,2]][0]", "v = 1");

    test_value("'abc'[1n]", "'b'");
    test_value("['a', 'b'][1n]", "'b'");
    test_same_value("'abc'[-1n]");
    test_same_value("'abc'[9007199254740992n]");

    // `delete` of a non-configurable property is false, or a TypeError in strict mode
    test_same("v = delete 'a'[0]");
    test_same("v = delete '😀'[0]");
    test_same("v = delete 'abc'.length");
    test("v = delete 'abc'['length']", "v = delete 'abc'.length");
    test_same("v = delete [1, 2].length");
    test_same("v = delete Number.MAX_SAFE_INTEGER");
    test_same("v = delete Number.NaN");
    test("v = delete Number['NaN']", "v = delete Number.NaN");

    // property access should be kept to keep `this` value
    test(
        "
        function f(){ console.log(this[0]) }
        ['PASS',f][1]()
    ",
        "['PASS', function() { console.log(this[0]); }][1]();",
    );
    test(
        "
        function f(){ console.log(this[0]) }
        ['PASS',f][1]``
    ",
        "['PASS', function() { console.log(this[0]); }][1]``;",
    );
}

#[test]
fn test_fold_starts_with() {
    test_same("v = 'production'.startsWith('prod', 'bar')");
    test("v = 'production'.startsWith('prod')", "v = !0");
    test("v = 'production'.startsWith('dev')", "v = !1");
    test(
        "const node_env = 'production'; v = node_env.toLowerCase().startsWith('prod')",
        "const node_env = 'production'; v = !0",
    );
}

#[test]
fn test_fold_encode_uri() {
    test("x = encodeURI()", "x = 'undefined'");
    test("x = encodeURI('hello')", "x = 'hello'");
    test("x = encodeURI('hello world')", "x = 'hello%20world'");
    test(
        "x = encodeURI('http://example.com/path?a=1&b=2#hash')",
        "x = 'http://example.com/path?a=1&b=2#hash'",
    );
    test("x = encodeURI('a;b,c/d?e:f@g&h=i+j$k')", "x = 'a;b,c/d?e:f@g&h=i+j$k'");
    test("x = encodeURI('ABC-_abc.!~*()123')", "x = 'ABC-_abc.!~*()123'");
    test("x = encodeURI('hello<>\"')", "x = 'hello%3C%3E%22'");
    test("x = encodeURI('hello\\t\\n')", "x = 'hello%09%0A'");
    test("x = encodeURI('café')", "x = 'caf%C3%A9'");
    test_same("x = encodeURI('测试')"); // the folded literal is longer

    test_same("x = encodeURI('a', 'b')");
    test_same("x = encodeURI(x)");
}

#[test]
fn test_fold_encode_uri_component() {
    test("x = encodeURIComponent()", "x = 'undefined'");
    test("x = encodeURIComponent('hello')", "x = 'hello'");
    test("x = encodeURIComponent('ABC-_abc.!~*()123')", "x = 'ABC-_abc.!~*()123'");
    test(
        "x = encodeURIComponent('a;b,c/d?e:f@g&h=i+j$k')",
        "x = 'a%3Bb%2Cc%2Fd%3Fe%3Af%40g%26h%3Di%2Bj%24k'",
    );
    test("x = encodeURIComponent('#')", "x = '%23'");
    test("x = encodeURIComponent('hello world')", "x = 'hello%20world'");
    test("x = encodeURIComponent('hello<>\"')", "x = 'hello%3C%3E%22'");
    test("x = encodeURIComponent('café')", "x = 'caf%C3%A9'");
    test("x = encodeURIComponent('测试')", "x = '%E6%B5%8B%E8%AF%95'");

    test_same("x = encodeURIComponent('a', 'b')");
    test_same("x = encodeURIComponent(x)");
}

#[test]
fn test_fold_decode_uri() {
    test("x = decodeURI()", "x = 'undefined'");
    test("x = decodeURI('hello%20world')", "x = 'hello world'");
    test("x = decodeURI('hello')", "x = 'hello'");
    test(
        "x = decodeURI('a%3Bb%2Cc%2Fd%3Fe%3Af%40g%26h%3Di%2Bj%24k')",
        "x = 'a%3Bb%2Cc%2Fd%3Fe%3Af%40g%26h%3Di%2Bj%24k'",
    );
    test("x = decodeURI('%2f')", "x = '%2f'"); // `/`, lower case
    test("x = decodeURI('%23')", "x = '%23'"); // `#`
    test("x = decodeURI('%23hash')", "x = '%23hash'");
    test("x = decodeURI('hello%3C%3E%22')", "x = 'hello<>\"'");
    test("x = decodeURI('hello%09%0A')", "x = 'hello\\t\\n'");
    test("x = decodeURI('caf%C3%A9')", "x = 'café'");
    test("x = decodeURI('%E6%B5%8B%E8%AF%95')", "x = '测试'");

    test_same("x = decodeURI('%ZZ')"); // URIError
    test_same("x = decodeURI('%A')"); // URIError

    test_same("x = decodeURI('a', 'b')");
    test_same("x = decodeURI(x)");
}

#[test]
fn test_fold_decode_uri_component() {
    test("x = decodeURIComponent()", "x = 'undefined'");
    test("x = decodeURIComponent('hello%20world')", "x = 'hello world'");
    test("x = decodeURIComponent('hello')", "x = 'hello'");
    test(
        "x = decodeURIComponent('a%3Bb%2Cc%2Fd%3Fe%3Af%40g%26h%3Di%2Bj%24k')",
        "x = 'a;b,c/d?e:f@g&h=i+j$k'",
    );
    test("x = decodeURIComponent('%23')", "x = '#'");
    test("x = decodeURIComponent('%23hash')", "x = '#hash'");
    test("x = decodeURIComponent('hello%3C%3E%22')", "x = 'hello<>\"'");
    test("x = decodeURIComponent('hello%09%0A')", "x = 'hello\\t\\n'");
    test("x = decodeURIComponent('caf%C3%A9')", "x = 'café'");
    test("x = decodeURIComponent('%E6%B5%8B%E8%AF%95')", "x = '测试'");

    test_same("x = decodeURIComponent('%ZZ')"); // URIError
    test_same("x = decodeURIComponent('%A')"); // URIError

    test_same("x = decodeURIComponent('a', 'b')");
    test_same("x = decodeURIComponent(x)");
}

#[test]
fn test_fold_uri_roundtrip() {
    test("x = decodeURI(encodeURI('hello world'))", "x = 'hello world'");
    test("x = decodeURIComponent(encodeURIComponent('hello world'))", "x = 'hello world'");
    test(
        "x = decodeURIComponent(encodeURIComponent('a;b,c/d?e:f@g&h=i+j$k'))",
        "x = 'a;b,c/d?e:f@g&h=i+j$k'",
    );
    test("x = decodeURI(encodeURI('café'))", "x = 'café'");
    test("x = decodeURIComponent(encodeURIComponent('测试'))", "x = '测试'");
}

#[test]
fn test_fold_global_is_nan() {
    test_value("isNaN()", "!0");
    test_value("isNaN(NaN)", "!0");
    test_value("isNaN(123)", "!1");
    test_value("isNaN('123')", "!1");
    test_value("isNaN('abc')", "!0");
    test_value("isNaN('')", "!1");
    test_value("isNaN(' ')", "!1");
    test_value("isNaN(null)", "!1");
    test_value("isNaN(Infinity)", "!1");
    test_value("isNaN(-Infinity)", "!1");

    test_same_value("isNaN(unknown)");
    test_same_value("isNaN((foo, 0))"); // foo may have sideeffect
}

#[test]
fn test_fold_global_is_finite() {
    test_value("isFinite()", "!1");
    test_value("isFinite(123)", "!0");
    test_value("isFinite(123.45)", "!0");
    test_value("isFinite('123')", "!0");
    test_value("isFinite('')", "!0");
    test_value("isFinite(' ')", "!0");
    test_value("isFinite(null)", "!0");
    test_value("isFinite(NaN)", "!1");
    test_value("isFinite(Infinity)", "!1");
    test_value("isFinite(-Infinity)", "!1");
    test_value("isFinite('abc')", "!1");
    test_same_value("isFinite(unknown)");
    test_same_value("isFinite((foo, 0))"); // foo may have sideeffect
}

#[test]
fn test_fold_regex_source() {
    test_value("/abc def/.source", "'abc def'");
    test_value("/\\d+/.source", "'\\\\d+'");
    test_value("/[a-z]/.source", "'[a-z]'");
    test_value("/a|b/.source", "'a|b'");
    test_value("/^test$/.source", "'^test$'");
    test_value("/./.source", "'.'");
    test_value("/.*/.source", "'.*'");

    test_value("/abc def/i.source", "'abc def'");
    test_same_value("/(/.source"); // this regex is invalid
    test_value("/\\u{}/.source", "'\\\\u{}'");
    test_same_value("/\\u{}/u.source"); // this regex is invalid, also u flag is not supported by ES2015

    // Preserve newer RegExp syntax unless every configured target supports it.
    test_same_value("/a/u.source");
    for (source, expected, unsupported_target, supported_target) in [
        ("x = /a/y.source", "x = 'a'", "chrome48", "es2015"),
        ("x = /a/u.source", "x = 'a'", "chrome49", "es2015"),
        ("x = /a/s.source", "x = 'a'", "es2017", "es2018"),
        ("x = /a/d.source", "x = 'a'", "es2021", "es2022"),
        ("x = /a/v.source", "x = 'a'", "es2023", "es2024"),
        ("x = /(?<name>a)/.source", "x = '(?<name>a)'", "es2017", "es2018"),
        (r"x = /\p{Ll}/u.source", r"x = '\\p{Ll}'", "es2017", "es2018"),
        ("x = /(?<=a)b/.source", "x = '(?<=a)b'", "es2017", "es2018"),
        ("x = /(?<name>a)|(?<name>b)/.source", "x = '(?<name>a)|(?<name>b)'", "es2024", "es2025"),
        ("x = /(?i:a)/.source", "x = '(?i:a)'", "es2024", "es2025"),
    ] {
        test_target(source, source, unsupported_target);
        test_target(source, expected, supported_target);
    }
}
