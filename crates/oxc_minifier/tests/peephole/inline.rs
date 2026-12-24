use oxc_span::SourceType;

use crate::{
    CompressOptions, CompressOptionsUnused, TreeShakeOptions, test_options,
    test_options_source_type, test_same_options, test_same_options_source_type, test_smallest,
};

#[test]
fn inline_object_properties() {
    test_smallest(
        "const styles = {
            root: 'Card_root_a1b2c3', header: 'Card_header_d4e5f6', body: 'Card_body_g7h8i9',
            unusedFooter: 'Card_footer_j0k1l2', unusedBadge: 'Card_badge_m3n4o5'
        };
        export function Card(props) {
            return { root: styles.root, primary: styles.header, secondary: styles.header,
                content: props.active ? styles.body : null };
        }",
        "export function Card(props) {
            return { root: 'Card_root_a1b2c3', primary: 'Card_header_d4e5f6',
                secondary: 'Card_header_d4e5f6', content: props.active ? 'Card_body_g7h8i9' : null };
        }",
    );
    test_smallest(
        "const config = {context: void 0}; export function isHydrating() { return !!config.context; }",
        "export function isHydrating() { return !1; }",
    );
    test_smallest(
        "var table = {one: 1, 'two-keys': 2, 3: 3, one: 4}; use(table.one, table['two-keys'], table[3]);",
        "use(4, 2, 3);",
    );
    test_smallest(
        "export function read() { let obj = {flag: true, missing: null}; return [obj?.flag, obj?.['missing']]; }",
        "export function read() { return [!0, null]; }",
    );
    test_smallest(
        "const obj = {a: 'too long to duplicate', b: 2, c: 3}; use(obj.a, obj.a, obj.b);",
        "const obj = {a: 'too long to duplicate'}; use(obj.a, obj.a, 2);",
    );
    test_smallest(
        "const obj = {x: 1}; export function read(obj) { return obj.x; } use(obj.x);",
        "export function read(obj) { return obj.x; } use(1);",
    );
    test_smallest(
        "const obj = {x: 1, y: 2}, alias = obj, key = 'y'; use(alias.x, alias[key]);",
        "use(1, 2);",
    );
    test_smallest(
        "const obj = {x: 1, y: 2}; if (false) escape(obj); use(obj.x, obj.y);",
        "use(1, 2);",
    );
    test_smallest(
        "const red = 'red', styles = {red, green: 'green', blue: 'blue'}; use(styles.red, styles.green);",
        "use('red', 'green');",
    );
    test_smallest(
        "const codes = {a: 65, b: 66};
        const sep = {s: String.fromCharCode(codes.a), p: String.fromCharCode(codes.b)};
        use(sep.s, sep.s, sep.p, sep.p);",
        "use('A', 'A', 'B', 'B');",
    );
    test_smallest(
        "const codes = {a: 65, b: 66}, alias = codes;
        const sep = {s: String.fromCharCode(alias.a), p: String.fromCharCode(alias.b)};
        use(sep.s, sep.p);",
        "use('A', 'B');",
    );
    test_smallest(
        "var metadata = {name: 'pkg'}, version = '1.2.3';
        var pkg = {metadata, version}; const alias = pkg; use(alias.version, alias.version);",
        "use('1.2.3', '1.2.3');",
    );
    test_smallest(
        "const base = {x: 1, y: 2}; const obj = {...base, z: 3}; use(obj.x, obj.y);",
        "use(1, 2);",
    );
    test_smallest(
        "function make() { return {x: 1, y: 2, z: 3}; } const obj = make(); use(obj.x, obj.y);",
        "use(1, 2);",
    );
}

#[test]
fn inline_cascading_object_properties() {
    test_smallest(
        "const profile = {title: 'Products', domain: 'Commerce', unit: 'items', recordLabel: 'order'};
        const labels = {title: 'Summary', unit: profile.unit, recordLabel: profile.recordLabel};
        const formatter = new Intl.NumberFormat('en-US', labels.unit === 'USD'
            ? {style: 'currency', currency: 'USD', maximumFractionDigits: 0}
            : labels.unit === 'hours' ? {style: 'unit', unit: 'hour', maximumFractionDigits: 0}
            : {maximumFractionDigits: 0});
        export function render(n) {
            return labels.title + ': ' + formatter.format(n) + ' ' + labels.recordLabel;
        }",
        "const formatter = new Intl.NumberFormat('en-US', {maximumFractionDigits: 0});
        export function render(n) { return 'Summary: ' + formatter.format(n) + ' order'; }",
    );
}

#[test]
fn inline_dispatch_table() {
    test_smallest(
        "function blockquote(x) { return '> ' + x; }
        function emphasis(x) { return '*' + x + '*'; }
        emphasis.peek = function () { return '*'; };
        function inlineCode(x) { return '`' + x + '`'; }
        inlineCode.peek = function () { return '`'; };
        const handle = {blockquote, emphasis, inlineCode};
        export function run(x) { return handle.inlineCode(x); }",
        "function inlineCode(x) { return '`' + x + '`'; }
        inlineCode.peek = function () { return '`'; };
        export function run(x) { return inlineCode(x); }",
    );
}

#[test]
fn inline_dispatch_table_aliases() {
    test_smallest(
        "function f(x) { return x; } f.peek = () => 1; const t = {first: f, second: f};
        export function run(x) { return [t.first(x), t.second(x)]; }",
        "function f(x) { return x; } f.peek = () => 1;
        export function run(x) { return [f(x), f(x)]; }",
    );
}

#[test]
fn inline_dispatch_table_multiple_calls() {
    test_smallest(
        "function blockquote(x) { return '> ' + x; }
        function emphasis(x) { return '*' + x + '*'; }
        emphasis.peek = function () { return '*'; };
        function inlineCode(x) { return '`' + x + '`'; }
        inlineCode.peek = function () { return '`'; };
        function paragraph(x) { return 'p:' + x; }
        paragraph.peek = function () { return 'p'; };
        const handle = {blockquote, emphasis, inlineCode, paragraph};
        export function run(x, y) {
            return [handle.inlineCode(x), handle.paragraph(y), handle.inlineCode(y)];
        }",
        "function inlineCode(x) { return '`' + x + '`'; }
        function paragraph(x) { return 'p:' + x; }
        inlineCode.peek = function () { return '`'; }, paragraph.peek = function () { return 'p'; };
        export function run(x, y) { return [inlineCode(x), paragraph(y), inlineCode(y)]; }",
    );
}

#[test]
fn keep_observable_dispatch_table() {
    for source in [
        "function f(x) { return x; } f.peek = () => 1; const t = {f};
        export function run(x) { return [t.f(x), t.f]; }",
        "function f(x) { return x; } f.peek = () => 1; const t = {f};
        export function run(x) { return t.f(x); }
        export function other(f) { return t.f(f); }",
        "function f() { return this; } f.peek = () => 1; const t = {f};
        export function run() { return t.f(); }",
        "function f(x = this) { return x; } f.peek = () => 1; const t = {f};
        export function run() { return t.f(); }",
        "function f() { return () => this; } f.peek = () => 1; const t = {f};
        export function run() { return t.f(); }",
        "function f(x) { return eval(x); } f.peek = () => 1; const t = {f};
        export function run(x) { return t.f(x); }",
        "import './cycle.js'; function f(x) { return x; } f.peek = () => 1; const t = {f};
        export function run(x) { return t.f(x); }",
        "function f(x) { return x; } f.peek = () => 1, run(); const t = {f};
        export function run(x) { return t.f(x); }",
        "function f(x) { return x; } f.peek = () => 1; const t = {f, __proto__: null};
        export function run(x) { return t.f(x); }",
        "function f(x) { return x; } f.peek = () => 1; const t = {f};
        export function run(x) { return [t.f(x), t.toString()]; }",
        "function f(x) { return x; } f.peek = () => 1; const t = {f};
        export function run(x) { return [t.f(x), t.f?.(x)]; }",
        "function f(x) { return x; } f.peek = () => 1; const t = {f};
        export function run(x) { return [t.f(x), t.f = x]; }",
        "function f(x) { return x; } f.peek = () => 1; const t = {f, f};
        export function run(x) { return t.f(x); }",
        "function f(x) { return x; } f.peek = () => 1; const t = {f, ...other};
        export function run(x) { return t.f(x); }",
        "function f(x) { return x; } f.peek = () => 1; const t = {f, get x() { return this; }};
        export function run(x) { return t.f(x); }",
        "function f(x) { return x; } f.peek = () => 1; const t = {f, [effect()]: f};
        export function run(x) { return t.f(x); }",
        "function f(x) { return x; } f.peek = () => 1; const t = {f};
        export function run(x) { return [t.f(x), t[x](x)]; }",
        "function f(x) { return x; } f.peek = () => 1; const t = {f};
        export function run(x) { return [t.f(x), delete t.f]; }",
        "function f(x) { return x; } f.peek = () => 1; const t = {f};
        export function run(x) { return [t.f(x), x in t, {...t}]; }",
        "function f(x) { return x; } f.peek = () => 1; const t = {f};
        export function run(x) { return [t.f(x), f = x]; }",
        "function f(x) { return x; } f.name = () => 1; const t = {f};
        export function run(x) { return t.f(x); }",
        "function veryLongFunctionName(x) { return x; } veryLongFunctionName.peek = () => 1;
        const t = {f: veryLongFunctionName}; export function run(x) { return [t.f(x), t.f(x), t.f(x)]; }",
        "function f(x) { return x; } function g() { return this; }
        f.peek = () => 1, g.peek = () => 2; const t = {f, g};
        export function run(x) { return [t.f(x), t.g()]; }",
        "function f(x) { return x; } f.peek = () => 1; const t = {f, set x(v) { use(v); }};
        export function run(x) { return t.f(x); }",
        "function f(x) { return x; } f.peek = () => 1; const t = {f};
        export function run(x) { return [t.f(x), t.constructor()]; }",
        "function f(x) { return x; } f.peek = () => 1; const t = {f};
        export function run(x) { return [t.f(x), t]; }",
        "function f(x) { return x; } f.peek = () => 1; const t = {f};
        export function run(x) { return [t.f(x), t.f`x`]; }",
        "function f(x) { return x; } f.peek = () => 1; const t = {f};
        export function run(x) { return [t.f(x), t?.f(x)]; }",
        "function f(x) { return x; } f.peek = () => 1; const t = {f, self: () => t};
        export function run(x) { return t.f(x); }",
    ] {
        test_same_options(source, &CompressOptions::smallest());
    }
    test_same_options_source_type(
        "function f(x) { return x; } f.peek = () => 1; const t = {f};
        function run(x) { with (x) return t.f(x); }",
        SourceType::cjs().with_script(true),
        &CompressOptions::smallest(),
    );
}

#[test]
fn remove_unused_object_properties() {
    test_smallest(
        "const math = {scale: 2, double: x => x * 2, triple: x => x * 3};
        export function compute(x) { return math.double(x) + math.scale; }",
        "const math = {double: x => x * 2};
        export function compute(x) { return math.double(x) + 2; }",
    );
    test_smallest(
        "const obj = {fn: () => 1, unused: () => 2}; use(obj.fn, obj.fn);",
        "const obj = {fn: () => 1}; use(obj.fn, obj.fn);",
    );
    test_smallest(
        "export function f() {
            const obj = {x: 1, read: () => this.x, unused() {}};
            return [obj.read(), obj.read, obj.x];
        }",
        "export function f() {
            let obj = {read: () => this.x};
            return [obj.read(), obj.read, 1];
        }",
    );
    test_smallest(
        "const sharedConfig = {
            context: void 0,
            getContextId() { return getContextId(this.context.count); },
            getNextContextId() { return getContextId(this.context.count++); }
        };
        function getContextId(count) { return sharedConfig.context.id; }
        export function isHydrating(node) { return sharedConfig.context; }",
        "export function isHydrating(node) {}",
    );
    test_smallest(
        "const obj = {a: 'too long to duplicate', method() { helper(); },
            fn: function () { helper(); }, arrow: () => helper()};
        function helper() { effect(); }
        use(obj.a, obj.a);",
        "const obj = {a: 'too long to duplicate'}; use(obj.a, obj.a);",
    );
    test_smallest(
        "const obj = {a: 'too long to duplicate', unused: 2}; use(obj.a, obj.a);",
        "const obj = {a: 'too long to duplicate'}; use(obj.a, obj.a);",
    );
    test_smallest(
        "var table = {3: 'too long to duplicate', dead: 4}; use(table[3], table[3]);",
        "var table = {3: 'too long to duplicate'}; use(table[3], table[3]);",
    );
}

#[test]
fn keep_observable_object_properties() {
    let options = CompressOptions::smallest();
    for source in [
        "export const obj = {x: 1, y: 2}; use(obj.x);",
        "const obj = {x: 1, y: 2}; use(obj.x, obj);",
        "const obj = {x: 1, y: 2}; use(obj.x, obj[key]);",
        "const obj = {x: 1, y: 2}; use(obj.missing, obj.x);",
        "const obj = {x: 1, y: 2}; use(obj.x, obj.y = 3);",
        "const obj = {x: 1, y: 2}; use(obj.x++, obj.x);",
        "const obj = {x: 1, y: 2}; use([obj.x] = source, obj.x);",
        "const obj = {x: 1, y: 2}; use(delete obj.x, obj.x);",
        "const obj = {x: 1, y: 2}; use(delete obj?.x, obj.x);",
        "let obj = {x: 1, y: 2}; use(obj = other, obj.x);",
        "const obj = {x: 1, ...other}; use(obj.x, obj.x);",
        "const obj = {x: 1, [key]: 2}; use(obj.x, obj.x);",
        "const obj = {x: 1, __proto__: null}; use(obj.x, obj.x);",
        "const obj = {get x() { return this.y; }, y: 2}; use(obj.x, obj.x);",
        "const obj = {x: 1, read() { return this.x; }}; use(obj.read(), obj.read());",
        "const obj = {x: 1, read: function () { return this.x; }}; use(obj.read(), obj.read());",
        "const obj = {x: 1, fn: () => 2, read() { return this.x; }}; use(obj.fn(), obj.read());",
        "const obj = {x: 1, fn: () => obj.x}; use(obj.fn(), obj.fn());",
        "const obj = {x: 1, [effect()]() {}}; use(obj.x, obj.x);",
        "const obj = {x: 1, y: sideEffect()}; use(obj.x, obj.x);",
        "const obj = {x: 1, y: 2}; use(eval(code), obj.x);",
        "use(obj.x); const obj = {x: 1}; use(obj.x);",
        "use(read()); const obj = {x: 1}; export function read() { return obj.x; }",
        "import './cycle.js'; var obj = {x: 1}; export function read() { return obj.x; }",
    ] {
        test_same_options(source, &options);
    }
    crate::test_options_with_and_without_parens(
        "const obj = {x: 1, y: 2}; use(delete ((obj.x)), (obj.y));",
        "const obj = {x: 1, y: 2}; use(delete obj.x, obj.y);",
        &options,
    );
    crate::test_same("const obj = {x: 1, y: 2}; use(obj.x, obj.x);");
    test_same_options_source_type(
        "var obj = {x: 1, y: 2}; use(obj.x);",
        SourceType::cjs().with_script(true),
        &options,
    );
}

#[test]
fn inline_parameter_alias() {
    test_smallest(
        "export function foo(arg0) { const arg1 = arg0; console.log(arg1); return arg1; }",
        "export function foo(arg0) { return console.log(arg0), arg0; }",
    );
    test_smallest(
        "export function foo(arg0) { let arg1 = arg0; let arg2 = arg1; let arg3 = arg2; console.log(arg3); return arg3; }",
        "export function foo(arg0) { return console.log(arg0), arg0; }",
    );
    test_smallest(
        "export function foo(arg0) { { let arg1 = arg0; console.log(arg1); return arg1; } }",
        "export function foo(arg0) { return console.log(arg0), arg0; }",
    );
    test_smallest(
        "export function foo(arg0) { let arg1 = arg0; effect(); if (ok) { const arg2 = arg1; let arg3 = arg2; console.log(arg3); return arg3; } }",
        "export function foo(arg0) { if (effect(), ok) return console.log(arg0), arg0; }",
    );
    test_smallest(
        "export const foo = (first, value) => { let copy = value; return [copy, { copy }]; };",
        "export const foo = (first, value) => [value, { copy: value }];",
    );
    test_smallest(
        "export function foo(value) { const copy = value; copy.x = 1; return copy; }",
        "export function foo(value) { return value.x = 1, value; }",
    );
    test_smallest(
        "export function foo(value) { var copy = value; if (ok) { use(copy); } return copy; }",
        "export function foo(value) { return ok && use(value), value; }",
    );
}

#[test]
fn inline_alias_after_folding_iife_parameter_assignment() {
    test_smallest(
        "export function check(type) {
            var unique = fill(type);
            return reduce(unique) !== unique;
        }
        function fill(type) {
            return type.flags & 262143 ? type : type.cache || (type.cache = instantiate(type, mapper));
        }",
        "export function check(type) {
            var unique = type.flags & 262143 ? type : type.cache ||= instantiate(type, mapper);
            return reduce(unique) !== unique;
        }",
    );
}

#[test]
fn inline_local_alias() {
    test_smallest(
        "export function f() { let value = read(), first = value, second = first; return [second, second]; }",
        "export function f() { let value = read(); return [value, value]; }",
    );
    test_smallest(
        "export function f() { var value = read(); if (ok) { let copy = value; return [copy, copy]; } }",
        "export function f() { var value = read(); if (ok) return [value, value]; }",
    );
    test_smallest(
        "export function f() { if (ok) { const value = read(); { let copy = value; return [copy, { copy }]; } } }",
        "export function f() { if (ok) { let value = read(); return [value, { copy: value }]; } }",
    );
    test_smallest(
        "const value = read(), copy = value; use(copy, copy);",
        "const value = read(); use(value, value);",
    );
    test_smallest(
        "export function f() { class C {} let copy = C; return [copy, copy]; }",
        "export function f() { class C {} return [C, C]; }",
    );
}

#[test]
fn inline_commonjs_and_sloppy_function_aliases() {
    let options = CompressOptions::smallest();
    test_options_source_type(
        "function q() {}
        const x = q, y = q;
        exports.z = k;
        exports.x = x;
        exports.y = y;",
        "function q() {}
        exports.z = k, exports.x = q, exports.y = q;",
        SourceType::cjs(),
        &options,
    );
    test_options_source_type(
        "'use strict'; const m = r, p = m; h(m, p); function r() {}",
        "'use strict'; h(r, r); function r() {}",
        SourceType::cjs(),
        &options,
    );
    test_options_source_type(
        "function w() { var a = g(), b = a; if (t) { j(b); } return [a, s(), b]; }",
        "function w() { var a = g(); return t && j(a), [a, s(), a]; }",
        SourceType::script(),
        &options,
    );
}

#[test]
fn preserve_unstable_aliases() {
    let options = CompressOptions::smallest();
    for source in [
        "const copy = globalValue; use(copy, run(), copy);",
        "var value = read(), copy = value; use(value, value++, copy);",
        "var value = read(), copy = value; use(value, copy++, copy);",
        "var value = read(), copy = value; if (ok) { function value() {} } use(value, copy, copy);",
        "function fn() {} var copy = fn; if (ok) { function copy() {} } use(fn, copy, copy);",
        "var eval = read(), indirect = eval; use(eval, indirect('x'), indirect);",
        "var exports = read(), copy = exports; use(exports, arguments[0] = 1, copy);",
    ] {
        test_same_options_source_type(source, SourceType::cjs(), &options);
    }
    test_same_options_source_type(
        "function fn() {} const copy = fn; use(fn, copy, copy);",
        SourceType::script(),
        &options,
    );
}

#[test]
fn inline_inherits_aliases() {
    test_smallest(
        "function _inherits(subClass, superClass) {
            if (!superClass) throw Error();
            subClass.prototype = Object.create(superClass.prototype, { constructor: { value: subClass } });
            subClass.__proto__ = superClass;
        }
        export function create(Base) {
            _inherits(Child, Base);
            function Child() {}
            return Child;
        }",
        "export function create(Base) {
            if (!Base) throw Error();
            Child.prototype = Object.create(Base.prototype, { constructor: { value: Child } }), Child.__proto__ = Base;
            function Child() {}
            return Child;
        }",
    );
}

#[test]
fn inline_local_alias_preserves_prototype_write_hazard() {
    test_smallest(
        "export function f(proto) { let obj = {}, copy = obj; copy.__proto__ = proto; copy.x = 1; copy; }",
        "export function f(proto) { let obj = {}; obj.__proto__ = proto, obj.x = 1; }",
    );
}

#[test]
fn preserve_local_alias() {
    let options = CompressOptions::smallest();
    for source in [
        "export function f() { let value = read(), copy = value; return [copy, value++, copy]; }",
        "export function f() { let value = read(), copy = value; return [copy, () => value++, copy]; }",
        "export function f() { let value = read(), copy = value; return [copy, copy++, value]; }",
        "export function f() { let value = read(), copy = value; for (let value of list) use(value, copy); return [copy, value]; }",
        "export function f() { let copy = value, value = read(); return [copy, copy, value]; }",
        "export function f() { var copy = value, value = read(); return [copy, copy, value]; }",
        "export function f() { if (ok) var value = read(); let copy = value; return [copy, copy, value]; }",
        "export function f() { let value = read(), copy = value; return [copy, eval('value++'), copy]; }",
        "import { value } from 'mod'; const copy = value; use(copy, run(), copy);",
        "const value = read(); export function f() { let copy = value; return [copy, copy, value]; }",
    ] {
        test_same_options(source, &options);
    }
}

#[test]
fn preserve_parameter_alias() {
    let options = CompressOptions::smallest();
    for source in [
        "export function foo(value) { let copy = value; return [copy, value++, copy]; }",
        "export function foo(value) { let copy = value; return [copy, copy++, copy]; }",
        "export function foo(value) { let copy = value; return [copy, () => value++, copy]; }",
        "export function foo(value) { let copy = value; return [copy, value => copy]; }",
        "export function foo(value) { let copy = value; for (let value of list) use(copy, value); return copy; }",
        "export function foo(value) { if (ok) { let copy = value; for (let value of list) use(copy, value); return copy; } }",
        "export function foo(value) { let copy = value; return [copy, eval('value++'), copy]; }",
        "export function foo(value) { use(copy); var copy = value; return [copy, copy]; }",
        "export function foo(value) { let copy = value; var value = next(); return [copy, copy, value]; }",
        "export function foo() { let copy = value; var value = next(); return [copy, copy, value]; }",
    ] {
        test_same_options(source, &options);
    }
    test_smallest(
        "export function foo(value) { if (ok) { var copy = value; } return [copy, copy]; }",
        "export function foo(value) { if (ok) var copy = value; return [copy, copy]; }",
    );
    test_smallest(
        "export function foo(value) { let first = value; effect(); if (ok) { let copy = first; return [copy, value++, copy]; } }",
        "export function foo(value) { let first = value; if (effect(), ok) return [first, value++, first]; }",
    );
    test_same_options_source_type(
        "function foo(value) { let copy = value; return [copy, arguments[0] = 1, copy]; }",
        SourceType::script(),
        &options,
    );
}

#[test]
fn inline_constant_iife_arguments() {
    // https://github.com/oxc-project/oxc/issues/27379
    test_smallest("const f = x => x + 1; f(1);", "");
    test_smallest("const foo = x => x + 1; foo(1); export const bar = 1;", "export const bar = 1;");
    test_smallest("(x => x + 1)(1);", "");
    test_smallest("((x, y) => x + y)(1, 2);", "");
    test_smallest("(x => x + 1)(1 + 2);", "");
    test_smallest("(x => { return x + 1 })(1);", "");
    test_smallest("(x => x + 'b')('a');", "");
    test_smallest("(x => x + 1n)(1n);", "");

    // Parameter facts also reach nested closures, respecting shadowing.
    test_smallest("use((x => () => x + 1)(1));", "use(() => 2);");
    test_smallest("use((x => x + (x => x + 1)(2))(1));", "use(4);");
    test_smallest(
        "(x => effect(x))('a long string with many characters');",
        "effect('a long string with many characters');",
    );
}

#[test]
fn inline_omitted_iife_arguments() {
    test_smallest("use((x => x === void 0)());", "use(!0);");
    test_smallest("use(((x, y) => y === void 0 ? x : y)(42));", "use(42);");
    test_smallest("use(((x, y, z) => () => x + (y === z))(1));", "use(() => 2);");
    test_smallest(
        "(function (x, y) { effect(x === void 0, y === void 0) })(read());",
        "{ let x = read(); effect(x === void 0, !0) }",
    );
    test_smallest("((x, y) => effect(y === void 0))(sideEffect());", "sideEffect(), effect(!0);");
    test_smallest(
        "(function (x) { effect(arguments.length, x === void 0) })();",
        "(function (x) { effect(arguments.length, !0) })();",
    );

    let options = CompressOptions::smallest();
    for source in [
        "((x, y) => effect(y === void 0))(...values);",
        "((x = init()) => effect(x === void 0))();",
        "(x => (eval('x = 2'), effect(x === void 0)))();",
        "use((x => [() => x++, () => x === void 0])());",
    ] {
        test_same_options(source, &options);
    }
}

#[test]
fn inline_iife_arguments_preserves_side_effects() {
    test_smallest("(x => effect(x + 1))(1);", "effect(2);");
    test_smallest("(x => effect(x + 1))((sideEffect(), 1));", "sideEffect(), effect(2);");
    test_smallest("(x => x + 1)(1, sideEffect());", "sideEffect();");

    // The type of a nonconstant argument is unknown; a mixed BigInt addition throws.
    test_smallest("(x => x + 1)(value);", "value + 1;");
    test_smallest("(function (x) { return x + 1 })(value);", "value + 1;");
    test_smallest("(x => x + 1)(1n);", "1n + 1;");
    test_smallest("(x => x + 1)(Symbol());", "Symbol() + 1;");

    let options = CompressOptions::smallest();
    for source in [
        "use((x => (x++, () => x))(1));",
        "use((x => () => x++)(1));",
        "(x => (eval('x = 2'), effect(x)))(1);",
        "((x = sideEffect()) => effect(x))(1);",
        "(({ x }) => effect(x))(1);",
        "((...x) => effect(x))(1);",
        "((x, y) => effect(x, y))(...values, 1);",
        "((x, y) => effect(x, y))(1, ...values);",
    ] {
        test_same_options(source, &options);
    }

    // Redeclarations may replace the parameter before an earlier closure reads it.
    test_smallest(
        "(x => { function read() { effect(x) } function x() { sideEffect() } read() })(1);",
        "(x => { function x() { sideEffect() } effect(x) })(1);",
    );
}

#[test]
fn inline_constant_function_iife_arguments() {
    test_smallest("(function (x) { return x + 1 })(1);", "");
    test_smallest("(function (x) { return x + 1 })(1n);", "1n + 1;");
    test_smallest("const f = function (x) { return x + 1 }; f(1);", "");
    test_smallest("(function unused(x, y) { return x + y })(1, 2);", "");
    test_smallest("(function (x) { effect(x + 1) })(1);", "effect(2);");
    test_smallest(
        "(function (x) { effect(x + 1) })((sideEffect(), 1));",
        "sideEffect(), effect(2);",
    );
    test_smallest("use((function (x) { return () => x + 1 })(1));", "use(() => 2);");
    test_smallest(
        "(function (x) { effect(x) })('a long string with many characters');",
        "effect('a long string with many characters');",
    );

    // Explicit strict mode also makes regular script IIFEs eligible.
    test_options_source_type(
        "(function (x) { 'use strict'; effect(x + 1) })(1);",
        "(function (x) { 'use strict'; effect(2) })(1);",
        SourceType::cjs(),
        &CompressOptions::smallest(),
    );
}

#[test]
fn inline_function_iife_arguments_preserves_arguments_aliasing() {
    let options = CompressOptions::smallest();
    // Sloppy-mode parameters can change through mapped arguments or caller
    // introspection, without a resolved write to the parameter binding.
    for source in [
        "(function (x) { effect(x + 1) })(1);",
        "(function (x) { arguments[0] = 2, effect(x + 1) })(1);",
        "(function (x) { use(arguments), effect(x + 1) })(1);",
        "(function (x) { use(() => (arguments[0] = 2, x + 1)) })(1);",
        "(function (x) { var arguments; arguments[0] = 2, effect(x + 1) })(1);",
        "(function (x, x) { effect(x + 1) })(1, value);",
        "(function (x) { mutateCaller(), effect(x + 1) })(1);",
    ] {
        test_same_options_source_type(source, SourceType::cjs(), &options);
    }

    // Strict arguments objects do not alias the parameters, even in closures.
    test_smallest(
        "(function (x) { arguments[0] = 2, effect(x + 1) })(1);",
        "(function (x) { arguments[0] = 2, effect(2) })(1);",
    );
    test_smallest(
        "use((function (x) { return () => (arguments[0] = 2, x + 1) })(1));",
        "use((function (x) { return () => (arguments[0] = 2, 2) })(1));",
    );
}

#[test]
fn parameter_writes_preserve_mapped_arguments() {
    // https://github.com/oxc-project/oxc/issues/27473
    let options = CompressOptions::smallest();
    for source_type in [SourceType::script(), SourceType::cjs()] {
        test_same_options_source_type(
            "(function (a) { console.log(a = 'foo', arguments[0]) })('bar');",
            source_type,
            &options,
        );
        // Redeclarations create symbol-value metadata, but the parameter is
        // still observable through the mapped arguments object.
        for source in [
            "(function (a) { var a; console.log(a = 'foo', arguments[0]) })('bar');",
            "(function (a) { var a = 'baz'; console.log(a = 'foo', arguments[0]) })('bar');",
            "(function (a) { function a() {} console.log(a = 'foo', arguments[0]) })('bar');",
            "(function (a) { var a = 'foo'; console.log(arguments[0]) })('bar');",
            "(function (a, b) { var a, b; console.log(a = 'foo', b = 2, arguments[0], arguments[1]) })('bar', 1);",
            "(function (a, a) { var a; console.log(a = 'foo', arguments[0], arguments[1]) })('bar', 'baz');",
        ] {
            test_same_options_source_type(source, source_type, &options);
        }
    }
}

#[test]
fn parameter_writes_preserve_mapped_arguments_when_keeping_unused() {
    // Single-use substitution still runs when unused declarations are kept.
    let options =
        CompressOptions { unused: CompressOptionsUnused::Keep, ..CompressOptions::smallest() };
    for source in [
        "function f(a) { var a = function() {}; return [arguments, a]; } use(f);",
        "function s3(a) { var a = arguments; return a; } use(s3);",
        "(function (a) { var a = 'foo'; console.log(arguments[0]) })('bar');",
    ] {
        test_same_options_source_type(source, SourceType::script(), &options);
    }
    test_options_source_type(
        "function f(a) { var a = function() {}; return [arguments, a]; } use(f);",
        "use(function(a) { var a = function() {}; return [arguments, a]; });",
        SourceType::cjs(),
        &options,
    );
    test_options_source_type(
        "function s3(a) { var a = arguments; return a; } use(s3);",
        "use(function(a) { var a = arguments; return a; });",
        SourceType::cjs(),
        &options,
    );
    test_same_options_source_type(
        "(function (a) { var a = 'foo'; console.log(arguments[0]) })('bar');",
        SourceType::cjs(),
        &options,
    );
}

#[test]
fn unmapped_parameters_allow_unused_writes() {
    let options = CompressOptions::smallest();
    test_options_source_type(
        "(function (a) { 'use strict'; var a; console.log(a = 'foo', arguments[0]) })('bar');",
        "(function (a) { 'use strict'; console.log('foo', arguments[0]) })('bar');",
        SourceType::cjs(),
        &options,
    );
    test_options_source_type(
        "(function (a = 'baz') { var a; console.log(a = 'foo', arguments[0]) })('bar');",
        "(function (a = 'baz') { console.log('foo', arguments[0]) })('bar');",
        SourceType::cjs(),
        &options,
    );
    test_options_source_type(
        "(function (outer) { (a => { var a; console.log(a = 'foo', arguments[0]) })('bar') })('outer');",
        "(function (outer) { console.log('foo', arguments[0]) })('outer');",
        SourceType::cjs(),
        &options,
    );
    test_smallest(
        "(function (a) { var a; console.log(a = 'foo', arguments[0]) })('bar');",
        "(function (a) { console.log('foo', arguments[0]) })('bar');",
    );
}

#[test]
fn inline_function_iife_arguments_preserves_reentry_and_writes() {
    let options = CompressOptions::smallest();
    test_smallest(
        "(function (x) { use(() => x++), effect(x + 1) })(1);",
        "{ let x = 1; use(() => x++), effect(x + 1) }",
    );
    // The function's own name may be used to call it with different arguments.
    for source in [
        "(function f(x) { x && f(0), effect(x + 1) })(1);",
        "use((function f(x) { return () => (use(f), x + 1) })(1));",
        "(function (x) { eval('x = 2'), effect(x + 1) })(1);",
        "(function (x) { function x() {} effect(x + 1) })(1);",
    ] {
        test_same_options(source, &options);
    }
}

// https://github.com/oxc-project/oxc/issues/24531
// A `var` assigned only inside a conditional holds its hoisted `undefined`
// on the untaken path; single-statement block flattening produces a
// brace-less `if (c) var x = v;` whose declarator has no block scope, so
// the value must not be treated as write-once.
#[test]
fn conditional_var_declarator_not_inlined() {
    let options = CompressOptions::smallest();
    test_options(
        "function t() { if (window.x) { var callback = true } return () => callback ? 'ng' : 'ok'; } NOOP(t());",
        "NOOP(function() { if (window.x) var callback = !0; return () => callback ? 'ng' : 'ok'; }());",
        &options,
    );
    // The already-flattened form.
    test_options(
        "function t() { if (window.x) var callback = true; return () => callback ? 'ng' : 'ok'; } NOOP(t());",
        "NOOP(function() { if (window.x) var callback = !0; return () => callback ? 'ng' : 'ok'; }());",
        &options,
    );
}

#[test]
fn conditional_var_alternate_after_declarative_consequent_not_inlined() {
    // The alternate is still conditional when the consequent is itself
    // declarative and therefore has not ended the body's prelude.
    test_smallest(
        "function t(c) { if (c) var a = 1; else var flag = true; return () => flag ? 'ng' : 'ok'; } NOOP(t(value));",
        "NOOP(function(c) { if (c) var a = 1; else var flag = !0; return () => flag ? 'ng' : 'ok'; }(value));",
    );
}

#[test]
fn conditional_var_is_not_assumed_fresh() {
    // The untaken path leaves `x` undefined, so dropping the member write would
    // remove a TypeError.
    test_smallest(
        "export function f(a) { if (a) var x = {}; x.p = 1; }",
        "export function f(a) { if (a) var x = {}; x.p = 1; }",
    );
}

#[test]
fn single_conditional_falsy_var_still_folds_in_boolean_context() {
    // Both possible values (`undefined` and `false`) are falsy, so the special
    // boolean-context fact remains valid for a symbol with one declaration.
    test_smallest(
        "export function f(a) { if (a) var x = false; return x ? 'bad' : 'ok'; }",
        "export function f(a) { if (a) var x = !1; return 'ok'; }",
    );
}

// https://github.com/oxc-project/oxc/issues/24603
#[test]
fn conditional_var_redeclarations_do_not_overwrite_reaching_values() {
    test_smallest(
        "export function f(a) { if (a) var x = true; else var x = false; return x ? 'ok' : 'fail'; }",
        "export function f(a) { if (a) var x = !0; else var x = !1; return x ? 'ok' : 'fail'; }",
    );
    // The result must not depend on which branch traversal visits last.
    test_smallest(
        "export function f(a) { if (a) var x = false; else var x = true; return x ? 'ok' : 'fail'; }",
        "export function f(a) { if (a) var x = !1; else var x = !0; return x ? 'ok' : 'fail'; }",
    );
}

#[test]
fn redeclared_falsy_var_is_not_assumed_falsy() {
    // The dirty prelude withholds the first declaration's constant. A nested
    // reader can consume its independently cached boolean-falsy fact before
    // traversal reaches the later declaration.
    test_smallest(
        "export function outer() { sideEffect(); var x = false; function read() { return x ? 'T' : 'F'; } var x = true; return read(); }",
        "export function outer() { return sideEffect(), 'T'; }",
    );
    test_smallest(
        "export function outer() { sideEffect(); var x = false; function read() { return x ? 'T' : 'F'; } var x = true; return [read, read()]; }",
        "export function outer() { sideEffect(); var x = !1; function read() { return x ? 'T' : 'F'; } var x = !0; return [read, read()]; }",
    );
    // A conditional `var` that redeclares a parameter may leave the argument
    // value untouched, so the falsy initializer is not the only runtime value.
    test_smallest(
        "export function f(x, c) { if (c) var x = false; return x ? 'T' : 'F'; }",
        "export function f(x, c) { if (c) var x = !1; return x ? 'T' : 'F'; }",
    );
}

#[test]
fn redeclared_var_facts_are_disabled_before_first_use() {
    // A nested function is traversed before the later declaration. Semantic
    // redeclaration metadata must suppress the first declaration's constant
    // immediately; invalidating the slot on the second visit is too late.
    test_smallest(
        "export function outer() { var x = false; function read() { return x ? 'ok' : 'fail'; } var x = true; return read(); }",
        "export function outer() { return 'ok'; }",
    );
    test_smallest(
        "export function outer() { var x = false; function read() { return x ? 'ok' : 'fail'; } var x = true; return [read, read()]; }",
        "export function outer() { var x = !1; function read() { return x ? 'ok' : 'fail'; } var x = !0; return [read, read()]; }",
    );
}

#[test]
fn redeclared_var_fact_invalidation_is_conservative() {
    // Both declarations execute in order, so folding to `2` would be sound.
    // Keep the conservative output until the fact cache can model declaration
    // positions without weakening the early-consumer protection above.
    test_smallest(
        "export function f() { var x = 1; var x = 2; return () => x; }",
        "export function f() { var x = 1, x = 2; return () => x; }",
    );
}

#[test]
fn redeclared_vars_are_not_assumed_fresh() {
    // The last declaration visited is fresh, but the other branch may alias an
    // external object with an observable setter.
    test_smallest(
        "export function f(a, o) { if (a) var x = o; else var x = {}; x.p = 1; }",
        "export function f(a, o) { if (a) var x = o; else var x = {}; x.p = 1; }",
    );
    // As with constants, a nested consumer may run after a later declaration
    // even though traversal sees it while the first declaration's fact is set.
    test_smallest(
        "export function outer(o) { var x = {}; function write() { x.p = 1; } var x = o; write(); }",
        "export function outer(o) { var x = {}, x = o; x.p = 1; }",
    );
}

#[test]
fn conditional_labeled_var_declarator_not_inlined() {
    // A label introduces no scope, so the ancestry check must reject this
    // conditional body explicitly.
    test_smallest(
        "function t(c) { if (c) L: var flag = true; return () => flag ? 'ng' : 'ok'; } NOOP(t(value));",
        "NOOP(function(c) { if (c) var flag = !0; return () => flag ? 'ng' : 'ok'; }(value));",
    );
}

#[test]
fn unconditional_var_declarator_positions_still_inline() {
    let options = CompressOptions::smallest();
    // Unconditional declarators at the body top keep inlining.
    test_options(
        "function t() { var flag = false; return () => flag ? 'a' : 'b'; } NOOP(t());",
        "NOOP(() => 'b');",
        &options,
    );
    // Direct declarations terminate at the module's ProgramBody ancestor.
    test_options(
        "var flag = true; export function f() { return flag ? 'a' : 'b'; }",
        "export function f() { return 'a'; }",
        &options,
    );
    // Export declarations add one transparent ancestry wrapper before the
    // module's ProgramBody ancestor.
    test_options(
        "export var flag = true; export function f() { return flag ? 'a' : 'b'; }",
        "export var flag = !0; export function f() { return 'a'; }",
        &options,
    );
}

// https://github.com/oxc-project/oxc/issues/13051
#[test]
fn readonly_var() {
    // Top-level `var` with constant initializer, only read from inside a hoisted
    // function that is called after the declaration. Safe to inline because no
    // statement before the `var` can run code that reads it.
    test_smallest(
        "var used = false; function test() { if (used) return 123; return 321; } log(test());",
        "log(321);",
    );

    // Multiple readonly vars in a row — every preceding statement is itself a
    // safe `var = literal` so each one is inlineable in turn.
    test_smallest("var a = 1; var b = 2; function f() { return a + b; } log(f());", "log(3);");
}

#[test]
fn readonly_var_same_body() {
    test_smallest("var a = 1, b = 2, mask = a | b; log(a, b, mask);", "log(1, 2, 3);");
    test_smallest(
        "export function setup() { init(); var mapping = 300; if (ok) use(mapping); return mapping; }",
        "export function setup() { return init(), ok && use(300), 300; }",
    );
    test_smallest(
        "var flag = 1; export function read() { return flag; } log(flag);",
        "export function read() { return 1; } log(1);",
    );
    test_smallest("var version = '17.0.2'; effect(); log(version);", "effect(), log('17.0.2');");
    test_smallest("var __proto__ = 1; log({__proto__}, __proto__);", "log({['__proto__']: 1}, 1);");
    test_smallest("var large = 1001; log(large, large);", "log(1001, 1001);");
    let options = CompressOptions::smallest();
    test_same_options("var large = 1234567891; log(large, large);", &options);
    test_same_options("var label = 'long string'; log(label, label + '!');", &options);
    test_same_options("log(flag); var flag = 1; log(flag, flag);", &options);
    test_same_options(
        "setup(read); var flag = 1; function read() { return flag; } log(flag, read);",
        &options,
    );
    test_same_options(
        "var flag = (read(), 1); function read() { log(flag); } log(flag), read();",
        &options,
    );
}

#[test]
fn readonly_var_stable_expressions() {
    test_smallest(
        "var prefix = 'long string', label = prefix + '!'; use(prefix, () => label);",
        "var prefix = 'long string'; use(prefix, () => prefix + '!');",
    );
    test_smallest(
        "var low = 1000000001, high = 2000000001, width = ~(high - low); use(low, high, () => width);",
        "var low = 1000000001, high = 2000000001; use(low, high, () => ~(high - low));",
    );
    test_smallest(
        "var table = [1, 2], flag = true; use(table, table, () => flag);",
        "var table = [1, 2]; use(table, table, () => !0);",
    );
    let options = CompressOptions::smallest();
    test_same_options(
        "var low = 1000000001, high = 2000000001, width = high - low; use(low, high, low => width);",
        &options,
    );
    test_same_options(
        "var max = 4294967295, last = max - 1; use(max, () => last, () => last);",
        &options,
    );
    test_same_options("var obj = {}; use(() => obj);", &options);
    test_same_options("var val = /* @__PURE__ */ get(); use(() => val);", &options);
    test_same_options("var val = obj.value; use(() => val);", &options);
    test_same_options("var val = 1n / 0n; use(() => val);", &options);
    test_same_options(
        "var max = 4294967295; observe(read); var last = max - 1; function read() { return last; } use(max, read);",
        &options,
    );
    test_same_options_source_type(
        "function setup() { var max = 4294967295, last = max - 1; use(max, function() { with (obj) return last; }); }",
        SourceType::cjs().with_script(true),
        &options,
    );
}

#[test]
fn readonly_var_derived_array_limits() {
    test_smallest(
        "var max = 4294967295, last = max - 1, twice = last * 2; use(max, () => twice);",
        "var max = 4294967295; use(max, () => (max - 1) * 2);",
    );
    test_smallest(
        "var inf = 1 / 0, nan = 0 / 0, max = 4294967295, last = max - 1, half = max >>> 1; use(inf, inf, nan, nan, () => max, () => last, () => half);",
        "var inf = 1 / 0, nan = NaN, max = 4294967295; use(inf, inf, nan, nan, () => max, () => max - 1, () => max >>> 1);",
    );
    let options = CompressOptions::smallest();
    test_same_options("var max = 4294967295, last = max - 1; use(max, max => last);", &options);
    test_same_options(
        "var max = 4294967295, last = max - 1; max = next(), use(max, () => last);",
        &options,
    );
    test_same_options(
        "var max = 4294967295, last = max - 1; last = next(), use(max, () => last);",
        &options,
    );
    test_same_options(
        "var max = 4294967295, result = input / 0, last = max - 1; use(result, max, () => last);",
        &options,
    );
}

#[test]
fn readonly_var_sloppy_body() {
    let script = SourceType::cjs().with_script(true);
    let options = CompressOptions::smallest();
    test_options_source_type(
        "function setup() { var flag = 1; use([flag], () => flag); }",
        "function setup() { use([1], () => 1); }",
        script,
        &options,
    );
    test_options_source_type(
        "function setup() { init(); var flag = 1; function read() { return flag; } use(flag, read, read); }",
        "function setup() { function read() { return 1; } init(), use(1, read, read); }",
        script,
        &options,
    );
    test_same_options_source_type(
        "function setup() { var flag = 1; if (ok) { function flag() {} } use(flag, flag); }",
        script,
        &options,
    );
}

#[test]
fn readonly_var_only_reachable_after_initialization() {
    test_smallest(
        "export function setup() {
            dispatch();
            var CREATED = 0;
            function schedule() { return { state: CREATED }; }
            function init(state) { return state > CREATED; }
            return [schedule, init, schedule, init];
        }",
        "export function setup() {
            dispatch();
            function schedule() { return { state: 0 }; }
            function init(state) { return state > 0; }
            return [schedule, init, schedule, init];
        }",
    );
    test_smallest(
        "setup(); var state = 1; function read() { return state; } function call() { return read() + read(); } use(call, call, state);",
        "function read() { return 1; } function call() { return read() + read(); } setup(), use(call, call, 1);",
    );
    test_smallest(
        "setup(); var state = 1; function read(n) { return n ? read(n - 1) : state; } use(read);",
        "function read(n) { return n ? read(n - 1) : 1; } setup(), use(read);",
    );
    let options = CompressOptions::smallest();
    test_same_options(
        "setup(call); var state = 1; function read() { return state; } function call() { return read() + read(); } use(call, state);",
        &options,
    );
    test_same_options(
        "import './dep.js'; var state = 1; function read() { return state; } export function call() { return read() + read(); }",
        &options,
    );
    test_same_options(
        "setup(); var state = 1; export default function() { return state; }",
        &options,
    );
}

#[test]
fn readonly_var_in_class_static_block() {
    test_smallest(
        "export class A { static { var x = 2; use(x, x); } }",
        "export class A { static { use(2, 2); } }",
    );
    let options = CompressOptions::smallest();
    test_same_options("export class A { static { use(x); var x = 2; use(x, x); } }", &options);
    test_same_options(
        "export class A { static { setup(read); var x = 2; function read() { return x; } use(x, read); } }",
        &options,
    );
}

#[test]
fn readonly_var_unsafe_preceding_call() {
    // sapphi-red's case: a preceding call could invoke `output` before `foo` is
    // assigned. The read inside `output` would see `undefined`, so inlining
    // `foo` to `true` would change observable behavior — `foo` must stay.
    test_smallest(
        "output(); var foo = true; function output() { if (!foo) log('foo'); }",
        "foo || log('foo'); var foo = !0;",
    );
}

#[test]
fn readonly_var_unsafe_preceding_read() {
    // A preceding statement reads the var before its initializer runs;
    // the read must observe `undefined`, not the constant.
    test_smallest("var y = foo; var foo = 1; log(y);", "var y = foo, foo = 1; log(y);");

    // Canonical hoisting trap: the name is used directly before its own `var`
    // declaration, so the read sees the hoisted `undefined`. `console.log(a)`
    // must print `undefined`, never `0`.
    test_smallest("console.log(a); var a = 0;", "console.log(a); var a = 0;");
}

#[test]
fn readonly_var_reassigned() {
    // `foo` has a write reference, so even though `var foo = 1;` is at the top,
    // inlining is unsafe.
    test_smallest("var foo = 1; foo = 2; log(foo);", "var foo = 1; foo = 2, log(foo);");
}

// https://github.com/oxc-project/oxc/issues/31308
#[test]
fn readonly_var_property_write_prelude() {
    let options = CompressOptions {
        treeshake: TreeShakeOptions {
            property_write_side_effects: false,
            ..TreeShakeOptions::default()
        },
        ..CompressOptions::smallest()
    };
    let source = "export function Badge() { return 'ok'; } Badge.displayName = 'Badge'; var MAX = 3; export function f(v) { return v < MAX; }";
    let inlined = "export function Badge() { return 'ok'; } Badge.displayName = 'Badge'; export function f(v) { return v < 3; }";

    // By default a setter can call `f` before `MAX` is initialized.
    test_smallest(source, source);
    test_options(source, inlined, &options);

    // Folding the key to a static property also makes the write eligible.
    test_options(
        "export function Badge() {} Badge['display' + 'Name'] = 'Badge'; var MAX = 3; export function f(v) { return v < MAX; }",
        "export function Badge() {} Badge.displayName = 'Badge'; export function f(v) { return v < 3; }",
        &options,
    );

    // Pure calls and key coercion can observe the hoisted value of `MAX`.
    test_same_options(
        "export function Badge() {} Badge.x = /* @__PURE__ */ read(); var MAX = 3; export function read() { return MAX; }",
        &options,
    );
    test_same_options(
        "export function Badge() {} Badge[{ toString: read }] = 1; var MAX = 3; export function read() { return MAX; }",
        &options,
    );
    test_same_options(
        "export function A() {} export function B() {} /* @__PURE__ */ get().x = 1; var MAX = 3; export function get() { return MAX ? A : B; }",
        &options,
    );

    test_same_options(
        "export function Badge() {} Badge.x = init(); var MAX = 3; export function f(v) { return v < MAX; }",
        &options,
    );
    test_same_options(
        "export function Badge() {} Badge.x += 1; var MAX = 3; export function f(v) { return v < MAX; }",
        &options,
    );
    test_same_options("init(); var MAX = 3; export function f(v) { return v < MAX; }", &options);
}

#[test]
fn readonly_var_reassigned_cross_function_read() {
    // The read crosses a function boundary (the gap this path targets), but
    // `foo` is also reassigned. Substituting `1` would be wrong once `foo = 2`
    // runs before `f()` is called.
    test_smallest(
        "var foo = 1; foo = 2; function f() { return foo; } log(f());",
        "var foo = 1; foo = 2, log(foo);",
    );
    test_smallest(
        "var foo = 1; foo = 2; function f() { return foo; } log(f(), f());",
        "var foo = 1; function f() { return foo; } foo = 2, log(f(), f());",
    );
}

#[test]
fn readonly_var_reader_declared_before_var() {
    // Single-use `f` is inlined after `var foo = true`, letting the next pass
    // fold `foo` to `!0`. When `f` is multi-use and stays declared before
    // `var foo`, the constant isn't recorded until `exit_variable_declarator`.
    test_smallest("function f() { return foo; } var foo = true; log(f());", "log(!0);");
    test_smallest(
        "function f() { return foo; } var foo = true; log(f(), f());",
        "function f() { return foo; } var foo = !0; log(f(), f());",
    );
}

#[test]
fn readonly_var_with_imports_present() {
    // A circular importer can observe ANY module-private var our exported
    // functions/classes close over, regardless of export status. As long as the
    // module has any static import, skip inlining into closures.
    // Non-exported var captured by an exported function — the cyclic-closure
    // hazard Codex flagged. Must NOT inline.
    test_smallest(
        "import './b.js'; var flag = true; export function check() { return flag; }",
        "import './b.js'; var flag = !0; export function check() { return flag; }",
    );
    // A write-once falsy `var` read only in boolean context (`if (DEBUG)`) folds
    // even with imports present: the cyclic-import hazard is that an observer sees
    // the hoisted `undefined` instead of the init value, but in boolean context
    // `undefined` and the falsy init are indistinguishable (`if (undefined)` ===
    // `if (false)`), and an importer cannot write the binding to make it truthy.
    // So `DEBUG` collapses and `log` becomes a no-op. (boolean_falsy, #14001)
    test_smallest(
        "import './side-effect.js'; var DEBUG = false; function log(x) { if (DEBUG) console.log(x); } log('hi');",
        "import './side-effect.js';",
    );
    // Imports are hoisted, so an import appearing *after* the var in source
    // still triggers the gate — the pre-scan checks the whole body.
    test_smallest(
        "var flag = true; import './b.js'; export function check() { return flag; }",
        "var flag = !0; import './b.js'; export function check() { return flag; }",
    );
}

#[test]
fn readonly_var_with_reexports_present() {
    // `export * from` and `export { … } from` are module loaders too — they
    // evaluate foreign modules and create the same cyclic-eval hazard.
    test_smallest(
        "export * from './other.js'; var flag = true; export function check() { return flag; }",
        "export * from './other.js'; var flag = !0; export function check() { return flag; }",
    );
    test_smallest(
        "export { y } from './y.js'; var flag = true; export function check() { return flag; }",
        "export { y } from './y.js'; var flag = !0; export function check() { return flag; }",
    );
}

#[test]
fn readonly_var_through_declarative_exports() {
    // `export function …`, `export var <literal>`, `export { … }`, and
    // `export default function …` are declarative wrappers — no user code runs
    // at module init, so the body's declarative prelude continues through them
    // and a later var stays inlineable.
    test_smallest(
        "export function helper() {} export var A = 1; var b = 2; function f() { return b; } log(f());",
        "export function helper() {} export var A = 1; log(2);",
    );
    test_smallest(
        "export default function helper() {} var b = 2; function f() { return b; } log(f());",
        "export default function helper() {} log(2);",
    );
}

#[test]
fn readonly_var_export_default_expression_breaks_prelude() {
    // `export default <expr>` evaluates the expression at module init, which
    // can call user code. A later var must not inline.
    test_smallest(
        "export default sideEffect(); var b = 2; function f() { return b; } log(f());",
        "export default sideEffect(); log(2);",
    );
    test_smallest(
        "export default sideEffect(); var b = 2; export function f() { return b; }",
        "export default sideEffect(); var b = 2; export function f() { return b; }",
    );
}

#[test]
fn readonly_var_unsafe_destructuring_default_prelude() {
    // A preceding destructuring var with a default-call evaluates the call
    // before `flag = true`. If `flag` were inlined inside `inner`, the call
    // would observe `true` instead of the required hoisted `undefined`.
    test_smallest(
        "var [x = inner()] = ''; var flag = true; function inner() { return flag; } log(x);",
        "var [x = flag] = '', flag = !0; log(x);",
    );
}

#[test]
fn readonly_var_in_function_body() {
    // #2: same declarative-prelude analysis, applied to function bodies. The
    // var sits at the function's body scope and is read from a nested function,
    // which substitute_single_use_symbol can't reach.
    test_smallest(
        "function outer() { var flag = false; function inner() { return flag ? 1 : 2; } return inner(); } log(outer());",
        "log(2);",
    );
}

#[test]
fn readonly_var_in_function_body_unsafe_preceding_call() {
    // Same hoisting hazard as top-level: an observable call before the var
    // inside the function body could invoke a hoisted inner function that
    // reads `flag` as `undefined`. Skip.
    test_smallest(
        "function outer() { sideEffect(); var flag = true; function inner() { return flag; } return inner(); } log(outer());",
        "log((sideEffect(), !0));",
    );
    test_smallest(
        "function outer() { sideEffect(inner); var flag = true; function inner() { return flag; } return inner(); } log(outer());",
        "log(function() { sideEffect(inner); var flag = !0; function inner() { return flag; } return inner(); }());",
    );
}

#[test]
fn readonly_var_script_mode() {
    // Top-level `var` in script mode creates a property on the global object;
    // another script can mutate it between this line and a later function call.
    // Don't inline.
    test_options_source_type(
        "var used = false; function test() { if (used) return 123; return 321; } log(test());",
        "var used = !1; function test() { return used ? 123 : 321; } log(test());",
        SourceType::cjs().with_script(true),
        &CompressOptions::smallest(),
    );
}

#[test]
fn readonly_var_after_type_declaration() {
    // Type-only declarations (`type`, `interface`) are erased and run no code,
    // so they don't end the declarative prelude — a following readonly var
    // stays inlineable.
    test_options_source_type(
        "type T = number; interface I {} var b = 2; function f() { return b; } log(f());",
        "type T = number; interface I {} log(2);",
        SourceType::ts().with_module(true),
        &CompressOptions::smallest(),
    );
}

// A write-once falsy `var` flag read only in boolean context folds even past a
// dirty declarative prelude — the bundled `var hydrating = false` shape read by
// `if (hydrating)` throughout a framework runtime (Svelte/Vue, #14001). The
// value-context constant is withheld for hoisting safety, but `undefined`
// (pre-init) and the falsy init are indistinguishable in boolean context.
#[test]
fn fold_writeonce_falsy_var_in_boolean_context() {
    // Multiple same-frame boolean reads.
    test_smallest("var h = false; if (h) a(); if (h) b()", "");
    // Read inside a function, past a side-effectful prelude (`g()` runs first):
    // the hoisting gate withholds value-context folding; boolean context is sound.
    test_smallest("g(); var h = false; function f() { if (h) a() } f()", "g();");

    test_smallest("g(); var h = false; function f() { sink(h) } f()", "g(), sink(!1);");

    // Value context must NOT fold (a pre-init read would observe `undefined`).
    test_smallest(
        "g(f); var h = false; function f() { sink(h) }",
        "g(function() { sink(h); }); var h = !1;",
    );
    // Reassigned => not write-once => not folded.
    test_smallest("var h = false; h = 1; g(); if (h) a()", "var h = !1; h = 1, g(), h && a();");
    test_smallest("var h = false; h = 1; if (h) a()", "a()");

    // A `for-in` head assigns its binding on every iteration (Annex B.3.5), and
    // that write has no reference.
    test_options_source_type(
        "(function() { for (var k = 0 in o) if (k) a(k) })()",
        "(function() { for (var k = 0 in o) k && a(k); })();",
        SourceType::cjs(),
        &CompressOptions::smallest(),
    );

    // Script mode: a top-level `var` is a global another script can reassign, so
    // an in-module write count of 0 doesn't prove write-once — not folded.
    test_options_source_type(
        "var h = false; function f() { if (h) a() } f()",
        "var h = !1; function f() { h && a(); } f();",
        SourceType::cjs().with_script(true),
        &CompressOptions::smallest(),
    );
}

#[test]
fn r#const() {
    let options = CompressOptions::smallest();
    test_options("const foo = 1; log(foo)", "log(1)", &options);
    test_options("export const foo = 1; log(foo)", "export const foo = 1; log(1)", &options);

    test_options("let foo = 1; log(foo)", "log(1)", &options);
    test_options("export let foo = 1; log(foo)", "export let foo = 1; log(1)", &options);

    // A constant with a statically unknown type can still be a string.
    test_options(
        "function f() { const y = (true ? '5' : true) + 1; return [y, y]; } log(f());",
        "log(['51', '51']);",
        &options,
    );
    test_options(
        "function f() { const y = (true ? '5' : true) + null; return [y, y]; } log(f());",
        "log(function() { let y = '5null'; return [y, y]; }());",
        &options,
    );
}

// Exports and Script globals keep their declarations, so inlining even a single
// read duplicates the constant (undici's 72 kB `wasmBase64` string).
#[test]
fn keep_reads_of_retained_constant_declarations() {
    let options = CompressOptions::smallest();
    test_same_options(
        "export const s = 'a long string'; export function f() { return s; }",
        &options,
    );
    test_same_options_source_type(
        "const s = 'a long string'; module.exports = () => s;",
        SourceType::cjs().with_script(true),
        &options,
    );
    test_same_options("const s = 'a long string'; log(s); export { s as t };", &options);
    test_same_options("export const n = 123456; log(n)", &options);
    test_options(
        "export const EOC = -1; export function f() { return EOC; }",
        "export const EOC = -1; export function f() { return -1; }",
        &options,
    );

    // Retained declarations only inline when the printed value fits in the name.
    test_options(
        "export const n = 100, longName = 1; log(n, longName)",
        "export const n = 100, longName = 1; log(n, 1)",
        &options,
    );
    test_same_options("export const xxxxx = -1234; log(xxxxx ** foo)", &options);
    // Script globals and export declarations keep their names, so constants
    // that print no longer than the name still inline, except into a shorthand
    // property, which keeps the name as its key.
    test_options_source_type(
        "const ATTRIBUTE_NAME = 'sentry.op', INFINITE_LIMIT = Infinity;
        exports.ATTRIBUTE_NAME = ATTRIBUTE_NAME; use(INFINITE_LIMIT);
        module.exports = { ATTRIBUTE_NAME };",
        "const ATTRIBUTE_NAME = 'sentry.op', INFINITE_LIMIT = 1e400;
        exports.ATTRIBUTE_NAME = 'sentry.op', use(1e400), module.exports = { ATTRIBUTE_NAME };",
        SourceType::cjs().with_script(true),
        &options,
    );
    test_options(
        "export const secondsInHour = 3600; export const secondsInDay = secondsInHour * 24;",
        "export const secondsInHour = 3600, secondsInDay = 86400;",
        &options,
    );
    // A removable declaration still pays for the single copy.
    test_options(
        "const s = 'a long string'; export function f() { return s; }",
        "export function f() { return 'a long string'; }",
        &options,
    );
    // Folds that consume the value don't need the textual inline.
    test_options(
        "export const MODE = 'production'; if (MODE !== 'production') longFunction();",
        "export const MODE = 'production';",
        &options,
    );
}

// https://github.com/oxc-project/oxc/issues/20282
// Dead code guarded by a condition that depends on a read-only `const` is
// eliminated even when the `const` is referenced more than once. The value is
// resolved through `SymbolValue` constant tracking during constant evaluation,
// not single-use inlining, so the old refcount==1 restriction no longer blocks
// it.
#[test]
fn dead_code_depending_on_const() {
    // Exact reproduction from the issue: `ENABLE_PKG` is always `false`, so the
    // guarded call and both now-unused declarations are removed.
    test_smallest(
        "const MODE = 'production';
         const ENABLE_PKG = MODE === 'foo' || MODE === 'bar';
         if (ENABLE_PKG) { longFunction() }",
        "",
    );

    // Commenter's variant: `MODE` is read twice (in `ENABLE_PKG`'s initializer
    // and in the `if` test), yet the dead branch still folds away.
    test_smallest(
        "const MODE = 'production';
         const ENABLE_PKG = MODE === 'foo';
         if (MODE !== 'production') { longFunction() }",
        "",
    );

    test_smallest(
        "let MODE = 'production'; MODE = 'dev'; if (MODE !== 'production') { longFunction() }",
        "longFunction();",
    );
    // Negative case: a reassigned binding is not a constant, so the guard must
    // be preserved (no flow-sensitive last-write analysis here).
    test_smallest(
        "let MODE = 'production'; MODE = 'dev'; g(); if (MODE !== 'production') { longFunction() }",
        "let MODE = 'production'; MODE = 'dev', g(), MODE !== 'production' && longFunction();",
    );

    // Negative case: a non-constant initializer leaves the guard intact (the
    // value is inlined, but the call is not eliminated).
    test_smallest(
        "const MODE = globalThis.mode; if (MODE !== 'production') { longFunction() }",
        "globalThis.mode !== 'production' && longFunction();",
    );
}

// https://github.com/rolldown/rolldown/issues/10174
// A never-assigned binding with no initializer reads as `undefined`, but the
// textual inline prints `void 0` — longer than a mangled identifier read plus
// its share of a declaration, and with no initializer there is nothing whose
// removal pays for it. Keep the read; constant-driven folds still see the
// value through `SymbolValue` tracking.
#[test]
fn keep_value_context_read_of_uninitialized_binding() {
    let options = CompressOptions::smallest();
    // The exact rolldown#10174 shape: a value-context assignment read.
    test_options(
        "let undefinedVar; export let value; export function reset() { value = undefinedVar; }",
        "let undefinedVar; export let value; export function reset() { value = undefinedVar; }",
        &options,
    );
    // Multi-read value context.
    test_options(
        "let u; export function f() { g(u), g(u); }",
        "let u; export function f() { g(u), g(u); }",
        &options,
    );

    // Near-misses: folds that consume the value must keep working without the
    // textual inline — evaluation resolves the read through `SymbolValue`.
    test_options("let u; export function f() { return u; }", "export function f() {}", &options);
    test_options("let u; export function f() { if (u) g(); }", "export function f() {}", &options);
    test_options(
        "let u; export function f() { return u === void 0; }",
        "export function f() { return !0; }",
        &options,
    );
    // Near-miss: an explicit `undefined` initializer still inlines — the inline
    // eliminates the `= void 0` initializer text along with the declaration.
    test_options(
        "const foo = undefined; export function f() { g(foo); }",
        "export function f() { g(void 0); }",
        &options,
    );
}

#[test]
fn small_value() {
    let options = CompressOptions::smallest();
    test_options("const foo = 100000; log(foo), log(foo)", "log(100000), log(100000)", &options);
    test_options("const foo = -100000; log(foo), log(foo)", "log(-100000), log(-100000)", &options);
    test_options("const foo = 1234.5; log(foo), log(foo)", "log(1234.5), log(1234.5)", &options);
    test_options("const foo = 0.5; log(foo, foo)", "log(0.5, 0.5)", &options);
    test_options("const foo = 1e12; log(foo, foo, foo)", "log(1e12, 1e12, 1e12)", &options);
    test_options("const foo = 123456789; log(foo, foo)", "log(123456789, 123456789)", &options);
    test_same_options("const foo = -123456789; log(foo, foo)", &options);
    test_same_options("const foo = 0.13793103448275862; log(foo, foo)", &options);
    test_options("const foo = 12345; log(foo, foo, foo)", "log(12345, 12345, 12345)", &options);
    test_same_options("const foo = 12345; log(foo, foo, foo, foo)", &options);
    test_options(
        "const n = 999; log(n, n, n, n, n, n)",
        "log(999, 999, 999, 999, 999, 999)",
        &options,
    );
    test_options(
        "const n = 1e5; log(n, n, n, n, n, n)",
        "log(1e5, 1e5, 1e5, 1e5, 1e5, 1e5)",
        &options,
    );
    test_same_options("const n = -1e5; log(n, n, n, n)", &options);

    test_same_options("const foo = 0n; log(foo), log(foo)", &options);

    test_options("const foo = 'aaa'; log(foo), log(foo)", "log('aaa'), log('aaa')", &options);
    test_same_options("const foo = 'aaaa'; log(foo), log(foo)", &options);
    // A lone surrogate takes 3 bytes but prints as a 6-character escape.
    test_same_options(r"const foo = '\uD800'; log(foo), log(foo)", &options);

    test_options("const foo = true; log(foo), log(foo)", "log(!0), log(!0)", &options);
    test_options("const foo = false; log(foo), log(foo)", "log(!1), log(!1)", &options);
    test_options("const foo = undefined; log(foo), log(foo)", "log(void 0), log(void 0)", &options);
    test_options("const foo = null; log(foo), log(foo)", "log(null), log(null)", &options);

    test_options(
        r#"
        const o = 'o';
        const d = 'd';
        const boolean = false;
        var frag = `<p autocapitalize="${`w${o}r${d}s`}" contenteditable="${boolean}"/>`;
        console.log(frag);
        "#,
        r#"console.log('<p autocapitalize="words" contenteditable="false"/>');"#,
        &options,
    );
}

// https://github.com/oxc-project/oxc/issues/23844
// An ordinary function reads its own arguments object, so an outer binding
// named `arguments` must not be inlined into it.
#[test]
fn outer_arguments_binding_not_inlined_into_function() {
    let options = CompressOptions::smallest();
    // Outer block `let`.
    test_options_source_type(
        "use(function () { { let arguments = 1; return function () { return arguments[0]; }; } });",
        "use(function () { return function () { return arguments[0]; }; });",
        SourceType::cjs(),
        &options,
    );
    // Outer `var` in an enclosing function.
    test_options_source_type(
        "use(function () { var arguments = 1; return function () { return arguments[0]; }; });",
        "use(function () { return function () { return arguments[0]; }; });",
        SourceType::cjs(),
        &options,
    );
    // Top-level `const` in CommonJS and in a script.
    test_options_source_type(
        "const arguments = 1; use(function () { return arguments[0]; });",
        "use(function () { return arguments[0]; });",
        SourceType::cjs(),
        &options,
    );
    test_options_source_type(
        "const arguments = 1; use(function () { return arguments[0]; });",
        "const arguments = 1; use(function () { return arguments[0]; });",
        SourceType::cjs().with_script(true),
        &options,
    );
}
