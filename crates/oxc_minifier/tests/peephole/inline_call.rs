use oxc_span::SourceType;

use crate::{
    CompressOptions, test, test_options_with_iterations, test_same, test_same_options_source_type,
    test_same_smallest, test_smallest,
};

#[test]
fn direct_calls() {
    test_smallest(
        "function remove(x,y){return x & ~y} use(remove(a(),b()),remove(c(),d()))",
        "use(a() & ~b(),c() & ~d())",
    );
    test_smallest(
        "function add(x,y){return x+y} function mul(x,y){return x*y} use(add(mul(a,b),b),add(mul(c,d),d))",
        "use(a*b+b,c*d+d)",
    );
    test_smallest(
        "export function use(a,b){return [inc(a),inc(b)]} function inc(x){return x+1}",
        "export function use(a,b){return [a+1,b+1]}",
    );
    test_smallest("function mask(x){return x&1} use(mask(3),mask(4))", "use(1,0)");
    test_smallest(
        "function same(x,y){return x===y} use(same,same,same(a,b),same(c,d))",
        "function same(x,y){return x===y} use(same,same,a===b,c===d)",
    );
}

#[test]
fn argument_order() {
    for expr in ["~x & y", "y - x", "x && y", "x.p + y", "x + x", "x + captured", "this.x + y"] {
        test_same_smallest(&format!("function f(x,y){{return {expr}}} use(f(a(),b()),f(c(),d()))"));
    }
    test_same_smallest("function f(x){return x+x} use(f(a()),f(b()))");
    test_same_smallest("function f(x){return x} use(f(...a),f(b,c()))");
    test_same_smallest("function f(x=init()){return x} use(f(a),f(b))");
    test_same_smallest("function f({x}){return x} use(f(a),f(b))");
    test_smallest(
        "function f(x){return typeof x} use(f(missing),f(other))",
        "use(typeof (0,missing),typeof (0,other))",
    );
}

#[test]
fn reference_contexts() {
    test_same_smallest(
        "function f(x){return x} export const a=f(()=>{}),b=f(class{static x=this.name})",
    );
    test_same_smallest("function f(x){return x} export const a=f(()=>{}); use(f(1))");
    test_same_smallest("function f(x){return x} use(f(1)); export const a=f(()=>{})");
    test_smallest(
        "function f(x){return x||x} use(f(1)); export const a=f(()=>{})",
        "function f(x){return x} use(f(1)); export const a=f(()=>{})",
    );
    test_smallest("function f(x){return x} use(f(()=>{}),f(class{}))", "use(()=>{},class{})");
    test_smallest(
        "function id(x){return x} use(id(o.m)(),id(eval)(code),typeof id(missing))",
        "use((0,o.m)(),(0,eval)(code),typeof (0,missing))",
    );
    test_smallest(
        "function f(x){return x} use(/* @__NOINLINE__ */ f(a),f(b))",
        "function f(x){return x} use(/* @__NOINLINE__ */ f(a),b)",
    );
    test_same_smallest("function f(x){return x} use(f(a),f(b),f=other)");
    test_same_smallest("function f(x){return x} use(f(a),f(b),eval(code))");
    test_same_smallest("async function f(x){return x} use(f(a),f(b))");
    test_same_smallest("function* f(x){return x} use(f(a),f(b))");
    test_same_options_source_type(
        "function f(x){return x} use(f(a),f(b))",
        SourceType::script(),
        &CompressOptions::smallest(),
    );
}

#[test]
fn declaration_cost() {
    test_smallest(
        "function f(x){return x+(12345678-12345677)} use(f(a),f(b),f(c),f(d),f(e),f(g))",
        "use(a+1,b+1,c+1,d+1,e+1,g+1)",
    );
    test_options_with_iterations(
        "function has(x){return x!=null} use(has(a),has(b),has(c),has(d))",
        "use(a!=null,b!=null,c!=null,d!=null)",
        1,
        &CompressOptions::smallest(),
    );
    test_same_smallest("function f(x){return x+1} use(f(a),f(b)); export {f}");
    test_same_smallest(
        "function has(x){return x!=null} use(has(a),has(b),has(c),has(d),has(e),has(f),has(g),has(h),has(i),has(j))",
    );
    test_same_smallest("function has(x){return x!=null} use(has,has(a),has(b))");
    test_same_smallest("function has(x){return x!=null} use(has(a),/* @__NOINLINE__ */ has(b))");
    test_same("function has(x){return x!=null} use(has(a),has(b))");
    test_smallest(
        "function add(x,y){return x+y} function flip(x){return !x} use(flip(add(a,b)),flip(add(c,d)))",
        "use(!(a+b),!(c+d))",
    );
    test_same_smallest(
        "function f(x,y){return x&~y} use(f(a|b,c|d)===0,f(e|g,h|i)===0,f(j|k,l|m)===0,f(n|o,p|q)===0,f(r|s,t|u)===0,f(v|w,x|y)===0,f(z|aa,bb|cc)===0,f(dd|ee,ff|gg)===0)",
    );
}

#[test]
fn forwarding_chain() {
    use std::fmt::Write;

    let mut input = String::new();
    for i in (1..=20).rev() {
        write!(input, "function f{i}(x){{return f{}(x)}}", i - 1).unwrap();
    }
    input.push_str("function f0(x){return x+1} use(f20(a)");
    for i in 0..=20 {
        write!(input, ",f{i}(b)").unwrap();
    }
    input.push(')');
    test_smallest(&input, &format!("use(a+1{})", ",b+1".repeat(21)));
    test_smallest(
        "function has(x){return x!=null} function g(x){return has(x)} use(has,has,g(a),g(b))",
        "function has(x){return x!=null} use(has,has,a!=null,b!=null)",
    );
    test_same_smallest("function f(x){return g(x)} function g(x){return f(x)} use(f(a),g(b))");
    test_same_smallest("function f(x){return g(x)} function g(x,y){return x+y} use(f(a),f(b),g,g)");
}

#[test]
fn member_reads() {
    test_smallest(
        "function get(x){return x.value} use(get(a()),get(b?.c))",
        "use(a().value,(b?.c).value)",
    );
    test_smallest(
        "function at(x,y){return x[y]} use(at(a(),b()),at(c(),d()))",
        "use(a()[b()],c()[d()])",
    );
    test_smallest(
        "function get(x){return x.m} use(get(a)(),get(b)`tag`,delete get(c))",
        "use((0,a.m)(),(0,b.m)`tag`,(c.m,!0))",
    );
    test_same_smallest("function get(x,y){return x.m[y]} use(get(a(),b()),get(c(),d()))");
    test_same_smallest("function at(x,y){return x?.[y]} use(at(a(),b()),at(c(),d()))");
    test_same_smallest(
        "function f(x){return x.aVeryLongPropertyNameThatCostsTooMuchToDuplicate} use(f(a),f(b))",
    );
}

#[test]
fn branches() {
    test_smallest(
        "function f(x){return x?'yes':'no'} use(f(a),f(b))",
        "use(a?'yes':'no',b?'yes':'no')",
    );
    test_smallest("function f(x){return x??0} use(f(a||b),f(c)&&d)", "use((a||b)??0,(c??0)&&d)");
    test_smallest("function f(x){return x==='ok'} use(f(a),f(b))", "use(a==='ok',b==='ok')");
    test_same_smallest("function f(x,y){return x?y:0} use(f(a(),b()),f(c(),d()))");
    test_same_smallest("function f(x,y){return x??y} use(f(a(),b()),f(c(),d()))");
}

#[test]
fn initializers() {
    test_smallest("const f=(x,y)=>x&~y; use(f(a(),b()),f(c(),d()))", "use(a()&~b(),c()&~d())");
    test_smallest("let f=x=>{return x+1}; use(f(a),f(b))", "use(a+1,b+1)");
    test_smallest("var f=function(x){return x.p}; use(f(a),f(b))", "use(a.p,b.p)");
    test_smallest("var f=x=>x.p,g=f(a),h=f(b); use(g,h)", "var g=a.p,h=b.p; use(g,h)");
    test_smallest(
        "var f=x=>x+1; function run(){use(f(a),f(b))} run();run()",
        "function run(){use(a+1,b+1)} run(),run()",
    );
    test_same_smallest("use(f(a),f(b)); var f=x=>x+1");
    test_same_smallest("run();var f=x=>x+1; function run(){use(f(a),f(b))} run()");
    test_same_smallest("if(cond)var f=x=>x+1;use(f(a),f(b))");
    test_same_smallest("let f=x=>x+1; use(f(a),f(b),f=other)");
    test_same_smallest("let f=async x=>x+1; use(f(a),f(b))");
    test_same_smallest("let f=x=>x+1; use(f(a),f(b),eval(code))");
    test_same_smallest("const f=x=>x+1; export {f}; use(f(a),f(b))");
    test_same_smallest("let f=x=>x!=null; use(f(a),f(b),f(c),f(d),f(e))");
    test_same_smallest("let f=x=>x!=null; use(f(a),/* @__NOINLINE__ */ f(b))");
}

#[test]
fn mapped_arguments() {
    for source in [
        "globalThis.result=arguments[0](); var f=x=>!x; function exports(){return [f(2),f(3)]} globalThis.s=[exports,exports]",
        "var exports=x=>!x; arguments[0]=x=>x*3, use(exports(2),exports(3))",
        "function require(x){return !x} arguments[1]=x=>x*3, use(require(2),require(3))",
        "function module(x){return !x} function g(x){return module(x)} arguments[2]=x=>x*3, use(module(2),g(3),g(4))",
    ] {
        test_same_options_source_type(source, SourceType::cjs(), &CompressOptions::smallest());
    }
}

#[test]
fn sloppy_caller() {
    test_same_options_source_type(
        "function f(x){return x.y} function read(){return read.caller===f} var o=Object.defineProperty({},'y',{get:read}); use(f(o),f(o))",
        SourceType::cjs(),
        &CompressOptions::smallest(),
    );
    test_same_options_source_type(
        "function f(x){return +x} use(f(a), f(b))",
        SourceType::cjs(),
        &CompressOptions::smallest(),
    );
}

#[test]
fn print_cost() {
    test(
        "function f(x){return 1+x} use(f(+a),f(++b),f(--c),f(d++))",
        "function f(x){return 1+x} use(f(+a),f(++b),1+ --c,1+d++)",
    );
    test(
        "function f(x){return 1-x} use(f(-a),f(--b),f(++c),f(d--))",
        "function f(x){return 1-x} use(f(-a),f(--b),1- ++c,1-d--)",
    );
    test_smallest(
        "function f(){return (true).abc} use(f(),f(),f(),f(),f(),f(),f(),f())",
        "function f(){return (!0).abc} use(f(),f(),f(),f(),f(),f(),f(),f())",
    );
    test_same_smallest(
        "function f(x){return +x+123} use(f(+a),f(+a),f(+a),f(+a),f(+a),f(+a),f(+a),f(+a),f(+a),f(+a))",
    );
    test_same_smallest("function f(x){return x.length} use(f(1),f(1),f(1),f(1),f(1),f(1),f(1))");
    test_smallest(
        "function f(x){return x.length} use(f(a),f(b),f(c),f(d),f(e),f(g),f(h))",
        "use(a.length,b.length,c.length,d.length,e.length,g.length,h.length)",
    );
    test_same_smallest(
        "function f(x){return x**2} use(f(-a),f(-b),f(-c),f(-d),f(-e),f(-g),f(-h),f(-i),f(-j),f(-k),f(-l),f(-m),f(-n),f(-o))",
    );
    test_smallest(
        "function h(x){return x!=null}function m(x){return x&255}use(h(m(a)),h(m(b)),h(m(c)),h(m(d)),h(e),h(g),h(i),h(j),h(k))",
        "function h(x){return x!=null}use(h(a&255),h(b&255),h(c&255),h(d&255),h(e),h(g),h(i),h(j),h(k))",
    );
    test(
        "function f(x){return x+1} use(f(a+b),f(c)+d,f(e*g))",
        "function f(x){return x+1} use(a+b+1,c+1+d,e*g+1)",
    );
    test_same("function f(x){return x.c} use(f(a?.b),f(d?.b))");
    test("function f(){return true} use(f().x,f().y)", "function f(){return !0} use(f().x,f().y)");
}

#[test]
fn parameter_reads() {
    test_smallest(
        "export function run(a,b){function square(x){return x*x}return [square(a),square(b),square(4)]}",
        "export function run(a,b){return [a*a,b*b,16]}",
    );
    test_smallest(
        "export function run(a,b,c){function pick(x,y,z){return x?z:y}return [pick(a,b,c),pick(b,c,a)]}",
        "export function run(a,b,c){return [a?c:b,b?a:c]}",
    );
    test_smallest(
        "export function run(a,b){const f=x=>x<0?-x:x;return [f(a),f(b)]}",
        "export function run(a,b){return [a<0?-a:a,b<0?-b:b]}",
    );
    test_smallest(
        "export function run(a,b){function f(x,y){return y}return [f(a,b),f(b,a)]}",
        "export function run(a,b){return [b,a]}",
    );
    test_same_smallest("function f(x){return x*x} use(f(a.b),f(c.d))");
    test_same_smallest("function f(x){return x*x} use(f(a),f(b))");
    test_same_smallest("function f(x){return x===x} use(f({}),f({}))");
    test_smallest(
        "export function run(a){function f(x){return x.p+x.q}return [f(a),f(a),()=>a=next]}",
        "export function run(a){var _0;return [(_0=a).p+_0.q,(_0=a).p+_0.q,()=>a=next]}",
    );
    test_same_smallest(
        "export function run(a){function f(x){return x+x}return [f(a),f(a),eval(code)]}",
    );
}

#[test]
fn call_forms() {
    test_smallest("function inc(x){return x+1} use(inc?.(a()),inc?.(b()))", "use(a()+1,b()+1)");
    test_smallest(
        "function get(x){return x.m} use(get?.(a)(),get?.(b)())",
        "use((0,a.m)(),(0,b.m)())",
    );
    test_same_smallest("use(f?.(a),f?.(b));var f=x=>x+1");
    test_same_smallest("function f(x){return x+1} use(f?.(a),f?.(b),f=null)");
    test_smallest(
        "function mask(x,y){return x|y} use(mask(a()),mask(b()))",
        "use(a()|void 0,b()|void 0)",
    );
    test_smallest(
        "export function run(a){function type(x){return typeof x} return [type(a),type(missing),type()]}",
        "export function run(a){return [typeof a,typeof (0,missing),'undefined']}",
    );
}

#[test]
fn call_receivers() {
    test_smallest("function run(x){return x.m()} use(run(a),run(b))", "use(a.m(),b.m())");
    test_smallest(
        "function run(f){return f()} use(run(obj.m),run(obj?.m),run(eval))",
        "use((0,obj.m)(),(0,obj?.m)(),(0,eval)())",
    );
    test_same_smallest("function run(x,y){return x.m(y)} use(run(a(),b()),run(c(),d()))");
    test_same_smallest("function run(f){return /* @__NOINLINE__ */ f()} use(run(a),run(b))");
}

#[test]
fn aggregates() {
    test_smallest(
        "function pair(x,y){return [x,y]} use(pair(a(),b()),pair(c(),d()))",
        "use([a(),b()],[c(),d()])",
    );
    test_smallest("function wrap(x){return {x}} use(wrap(a),wrap(b))", "use({x:a},{x:b})");
    test_same_smallest(
        "function wrap(x){return {x}} use(wrap(()=>{}),wrap(class{static n=this.name}))",
    );
    test_same_smallest("function wrap(__proto__){return {__proto__}} use(wrap(a),wrap(b))");
}

#[test]
fn captures() {
    test_smallest(
        "export function run(a,b,c){function get(){return c}return [get(),c=a,get(),get()]}",
        "export function run(a,b,c){return [c,c=a,c,c]}",
    );
    test_smallest(
        "export function emit(a,b,c){function run(x){return c(x)}return [run(a),run(b)]}",
        "export function emit(a,b,c){return [c(a),c(b)]}",
    );
    test_smallest(
        "export function sample(){function get(){return c}use(get());var c=init();return get()}",
        "export function sample(){use(c);var c=init();return c}",
    );
    test_same_smallest(
        "export function outer(c){function get(){return c}return function(c){return [get(),get(),c]}}",
    );
    test_smallest(
        "export function setup(a,b,c){function run(x){return c(x)}return [run(a()),run(b())]}",
        "export function setup(a,b,c){return [c(a()),c(b())]}",
    );
    test_smallest(
        "export function setup(a,b,c){function get(x){return c[x]}return [get(a()),get(b())]}",
        "export function setup(a,b,c){return [c[a()],c[b()]]}",
    );
    test_smallest(
        "export function setup(a,b,c){function run(x){return c(x)}return [run(a(c=other)),run(b(c=other))]}",
        "export function setup(a,b,c){return a=a(c=other),[c(a),(b=b(c=other),c(b))]}",
    );
    test_smallest(
        "export function setup(a,b,c){function run(x){return c(x)}return [run(a(()=>c=other)),run(b())]}",
        "export function setup(a,b,c){return a=a(()=>c=other),[c(a),(b=b(),c(b))]}",
    );
    test_smallest(
        "export function setup(a,b,c){function run(x){return c?.(x)}return [run(a()),run(b())]}",
        "export function setup(a,b,c){return a=a(),[c?.(a),(b=b(),c?.(b))]}",
    );
    test_smallest(
        "export function setup(a,b,c){function run(x){return c.m(x)}return [run(a()),run(b())]}",
        "export function setup(a,b,c){return a=a(),[c.m(a),(b=b(),c.m(b))]}",
    );
    test_smallest(
        "export function run(a,b){function h(x){return Math.abs(x)}return [h(a()),h(b())]}",
        "export function run(a,b){return a=a(),[Math.abs(a),(b=b(),Math.abs(b))]}",
    );
    test_same_smallest(
        "export function run(a,b,c){function h(x){return c.m(x)}return c=>[h(a()),h(b())]}",
    );
    test_same_smallest(
        "export function run(a,b,c){function h(x){return c.m(x)}return [h(a()),h(b()),h]}",
    );
    test_smallest("function get(){return external} use(get(),get())", "use(external,external)");
}

#[test]
fn statement_results() {
    test_smallest(
        "export function run(a,b,c){function h(x){c(x)}return [h(a),h(b)]}",
        "export function run(a,b,c){return [void c(a),void c(b)]}",
    );
    test_smallest(
        "export function run(a,b,c){function h(x){c(x);return x}return [h(a),h(b)]}",
        "export function run(a,b,c){return c(a),c(b),[a,b]}",
    );
    test_smallest(
        "export function run(a,b,c,d){function h(x){if(x)c(x);else d(x)}return [h(a),h(b)]}",
        "export function run(a,b,c,d){function h(x){x?c(x):d(x)}return [h(a),h(b)]}",
    );
}

#[test]
fn folded_comparison_cost() {
    test_smallest(
        "function h(x){return x===123456} use(h(123456),h(0),h(5),h(12),h(13),h(42),h(100),h(123456))",
        "use(!0,!1,!1,!1,!1,!1,!1,!0)",
    );
    test_same_smallest(
        "function h(x){return x===123456} use(h(a),h(b),h(c),h(d),h(e),h(f),h(g),h(i))",
    );
}

#[test]
fn eager_arguments() {
    test_smallest("function h(x,y){return y-x}use(h(a(),1),h(2,b()))", "use(1-a(),b()-2)");
    test_smallest(
        "function h(x,y,z){return x?y:z}use(h(a(),1,2),h(b(),3,4))",
        "use(a()?1:2,b()?3:4)",
    );
    test_smallest(
        "function h(x,y){return x()&&y}use(h(a.m,1),h(b.m,2))",
        "use((0,a.m)()&&1,(0,b.m)()&&2)",
    );
    test_same_smallest("function h(x,y){return x*y+x}use(h(a(),1),h(b(),2))");
    test_same_smallest("function h(x,y){return x&&y}use(h(a(),1,c()),h(b(),2,d()))");
    test_same_smallest("function h(x,y){return y||x}use(h(a(),1),h(b(),2))");
    test_same_smallest("function h(x,y){return ~x&y}use(h(1,a()),h(2,b()))");
}

#[test]
fn temporaries() {
    test_smallest(
        "export function run(a,b,c,d){function h(x,y,z){return x?y:z}return [h(a,b(),c),h(c,d(),a)]}",
        "export function run(a,b,c,d){return b=b(),[a?b:c,(d=d(),c?d:a)]}",
    );
    test_smallest(
        "export function run(a,b,c,d){function h(x,y,z){return x?y:z}return [h(a,b(),0),h(c,1,d())]}",
        "export function run(a,b,c,d){return b=b(),[a?b:0,(d=d(),c?1:d)]}",
    );
    test_smallest(
        "export function run(a,b,c,d){function h(x,y){return x&&y}return [h(a,b(a=1)),h(c,d(c=1))]}",
        "export function run(a,b,c,d){var _0=a;return b=b(a=1),[_0&&b,(_0=c,d=d(c=1),_0&&d)]}",
    );
    test_smallest(
        "export function run(a,b,c,d){function h(x){return x*x}return [h(a()),h(b())]}",
        "export function run(a,b,c,d){return[(a=a())*a,(b=b())*b]}",
    );
    test_smallest(
        "export function run(a,b,c,d){function h(x,y){return y-x}return [h(a(),b()),h(c(),d())]}",
        "export function run(a,b,c,d){return a=a(),[b()-a,(c=c(),d()-c)]}",
    );
    test_smallest(
        "export function run(a,b,c,d){function h(x,y){return ~x&y}return [h(a(),b()),h(c(),d())]}",
        "export function run(a,b,c,d){return a=a(),b=b(),[~a&b,(c=c(),d=d(),~c&d)]}",
    );
    test_smallest(
        "export function run(a,b,c,d){function h(x,y){return x&&y}return [h(a(),b()),h(c(),d())]}",
        "export function run(a,b,c,d){return a=a(),b=b(),[a&&b,(c=c(),d=d(),c&&d)]}",
    );
    test_smallest(
        "export function run(a,b,c,d){function h(x,y){return x}return [h(a(),b()),h(c(),d())]}",
        "export function run(a,b,c,d){return a=a(),b(),[a,(c=c(),d(),c)]}",
    );
    test_smallest(
        "export function run(a,b,c,d){function h(x){return x+1}return [h(a(),b()),h(c(),d())]}",
        "export function run(a,b,c,d){return a=a(),b(),[a+1,(c=c(),d(),c+1)]}",
    );
}

#[test]
fn mixed_call_cost() {
    test_smallest(
        "export function run(a,b,c){function h(x){return c.m(x)}return [h(a),h(b())]}",
        "export function run(a,b,c){return [c.m(a),(b=b(),c.m(b))]}",
    );
    test_smallest(
        "export function run(a,b,c){function h(x){return c(x,x)}return [h(a),h(b())]}",
        "export function run(a,b,c){return [c(a,a),(b=b(),c(b,b))]}",
    );
    test_smallest(
        "export function run(a,b,c){function h(x){return c.m[x]}return [h(a)(),h(b())()]}",
        "export function run(a,b,c){return [(0,c.m[a])(),(b=b(),c.m[b])()]}",
    );
    test_same_smallest(
        "export function run(a,b,c){function h(x){return c.m(x)}return [h(a),h(b()),h]}",
    );
    test_same_smallest(
        "export function run(a,b,c){function h(x){return c.m(x)}return [h(a),h(b()),h(a),h(a),h(a),h(a),h(a),h(a)]}",
    );
}

#[test]
fn temporary_lifetimes() {
    test_smallest(
        "export function run(a,b,c,d){function h(x,y){return x&&y}return [h(a(),b),h(c,d())]}",
        "export function run(a,b,c,d){return[a()&&b,(d=d(),c&&d)]}",
    );
    test_smallest(
        "export function run(a,b,c,d){function h(x,y){return x&&y}return [h(a(),b),h(c,d()),h]}",
        "export function run(a,b,c,d){function h(x,y){return x&&y}return [a()&&b,h(c,d()),h]}",
    );
    test_smallest(
        "export function run(a,b){function h(x){return x*x}return [h(a.v),h(b.v)]}",
        "export function run(a,b){return[(a=a.v)*a,(b=b.v)*b]}",
    );
    test_smallest(
        "export function run(a,b){function h(x){return x*x}return [h(a()),h(b()),()=>a,()=>b]}",
        "export function run(a,b){var _0;return[(_0=a())*_0,(_0=b())*_0,()=>a,()=>b]}",
    );
    test_smallest(
        "export function run(a,b){function h(x){return x*x}while(h(a()))flush();return h(b())}",
        "export function run(a,b){for(var _0;(_0=a())*_0;)flush();return(b=b())*b}",
    );
    test_smallest(
        "export function run(a,b,c,d){function h(x,y,z){return x?y:z}return [h(a,b(),0),h(c,1,d()),b,d]}",
        "export function run(a,b,c,d){var _0=b();return[a?_0:0,(_0=d(),c?1:_0),b,d]}",
    );
}

#[test]
fn temporary_bailouts() {
    test_same_smallest(
        "export function run(a,b,c,d){function h(x,y){return x&&y}return [h(a(),h(b(),c())),h(d(),e())]}",
    );
    test_same_smallest(
        "export function run(a,b,c,d){function h(x){return x*x}return [h(a()),h(b()),h]}",
    );
    test_same_smallest(
        "export function run(a,b,c,d){function h(x){return x*x}return [h(a()),/* @__NOINLINE__ */h(b())]}",
    );
    test_same_smallest(
        "export function run(a,b,c,d){function h(x){return x*x}return [h(a()),h(b()),()=>h(c())]}",
    );
    test_same_smallest(
        "export function run(a,b,c,d){function h(x){return x*x}return [h(a()),h(b()),eval(code)]}",
    );
}

#[test]
fn optional_chains() {
    test_smallest("function f(x){return x?.m} use(f(a)(),f(b)())", "use((0,a?.m)(),(0,b?.m)())");
    test_smallest("function f(x){return x?.()} use(f(a.m),f(b.m))", "use((0,a.m)?.(),(0,b.m)?.())");
    test_smallest(
        "export function run(a,b,c){function f(x){return x?.m?.(c)}return [f(a),f(b)]}",
        "export function run(a,b,c){return [a?.m?.(c),b?.m?.(c)]}",
    );
    test_same_smallest("function f(x,y){return x?.(y)} use(f(a(),b()),f(c(),d()))");
}

#[test]
fn construction_and_literals() {
    test_smallest(
        "function make(C){return new C()} use(make(a()),make(b()))",
        "use(new (a())(),new (b())())",
    );
    test_smallest(
        "export function run(a,b,C){function make(x){return new C(x)}return [make(a),make(b)]}",
        "export function run(a,b,C){return [new C(a),new C(b)]}",
    );
    test_smallest(
        "export function run(a,b,c){function f(x){return c(...x)}return [f(a),f(b)]}",
        "export function run(a,b,c){return [c(...a),c(...b)]}",
    );
    test_smallest(
        "function label(x){return `a${x}`} use(label(a),label(b))",
        "use(`a${a}`,`a${b}`)",
    );
    test_smallest(
        "export function run(a,b){function f(x){return /a/g.test(x)}return [f(a),f(b)]}",
        "export function run(a,b){return [/a/g.test(a),/a/g.test(b)]}",
    );
}

#[test]
fn global_references() {
    test_smallest("function f() { return g(); } console.log(f(), f());", "console.log(g(),g());");
    test_smallest(
        "var helper = function() { return value }; run = () => helper() + helper()",
        "run = () => value + value",
    );
    test_smallest(
        "const read = () => value; export function run() { return read() + read(); }",
        "export function run() { return value + value; }",
    );
    test_smallest(
        "export function run(a,b){function h(x){return Math.abs(x)}return [h(a),h(b)]}",
        "export function run(a,b){return [Math.abs(a),Math.abs(b)]}",
    );
    test_same_smallest(
        "function get(){return value} export function run(value){return [get(),get()]}",
    );
    test_same_smallest("function get(){return arguments} use(get(),get())");
    test_smallest(
        "function get(){return missing} use(typeof get(),typeof get())",
        "use(typeof (0,missing),typeof (0,missing))",
    );
    test_smallest("function f(){return 1} use(f(a()),f(b()))", "use((a(),1),(b(),1))");
    test_smallest("function f(){return value} use(f(a()),f(b()))", "use((a(),value),(b(),value))");
}

#[test]
fn captured_writes() {
    test_options_with_iterations(
        "export let c; function set(x){{c=x}} export function run(a,b){set(a);set(b)}",
        "export let c; export function run(a,b){c=a,c=b}",
        3,
        &CompressOptions::smallest(),
    );
    test_smallest(
        "export function run(a,b,c){function h(x){return c=x}return [h(a()),h(b())]}",
        "export function run(a,b,c){return [a(),b()]}",
    );
    test_smallest(
        "export function run(a,b,c){function h(x){return c=x}return [h(a(c=1)),h(b(c=2)),c]}",
        "export function run(a,b,c){return [c=a(c=1),c=b(c=2),c]}",
    );
    test_same_smallest(
        "export function run(a,b,c){function h(x){return c=x}return [h(a()),h(()=>0).name,c]}",
    );
    test_smallest(
        "export function run(a,b,c){function h(x){return c.x=x}return [h(a(c=newObj)),h(b(c=other)),c]}",
        "export function run(a,b,c){return a=a(c=newObj),[c.x=a,(b=b(c=other),c.x=b),c]}",
    );
    test_smallest(
        "export function run(a,b,c){function h(x){return c=x}return [h(a),h(b)]}",
        "export function run(a,b,c){return [a,b]}",
    );
    test_smallest(
        "export function run(a,b,c){function h(x){c=x}return [h(a),h(b)]}",
        "export function run(a,b,c){return [void 0,void 0]}",
    );
    test_smallest(
        "export function outer(){var id=0;function next(){return ++id}return [()=>next(),id=>[next(),id],()=>({id})]}",
        "export function outer(){var _0=0;return [()=>++_0,id=>[++_0,id],()=>({id:_0})]}",
    );
    test_smallest(
        "export function run(a,b,c){function h(x){return c=x}return [h(a),h(b),c]}",
        "export function run(a,b,c){return [c=a,c=b,c]}",
    );
    test_smallest(
        "export function run(a,b,c){function h(x){return c+=x}return [h(a),h(b)]}",
        "export function run(a,b,c){return [c+=a,c+=b]}",
    );
    test_smallest(
        "export function run(c){function next(){return c++}return [next(),next(),c]}",
        "export function run(c){return [c++,c++,c]}",
    );
    test_smallest(
        "export function run(a,b,c){function h(x){return c.p=x}return [h(a),h(b)]}",
        "export function run(a,b,c){return [c.p=a,c.p=b]}",
    );
    test_same_smallest(
        "export function run(c){function next(){return c++}return c=>[next(),next(),c]}",
    );
    test_smallest(
        "export function run(a,b,c){function h(x){return c+=x}return [h(a()),h(b())]}",
        "export function run(a,b,c){return a=a(),[c+=a,(b=b(),c+=b)]}",
    );
    test_same_smallest("function h(x){return x++} use(h(a),h(b))");
}

#[test]
fn statement_cost() {
    test_smallest(
        "export function run(a,b){function log(x){console.log(x)}log(a);log(b)}",
        "export function run(a,b){console.log(a),console.log(b)}",
    );
    test_same_smallest(
        "export function run(a,b){function log(x){console.log(x)}return [log(a),log(b)]}",
    );
    test_same_smallest(
        "function style(x){return {transform:`scaleX(${x})`}} use(()=>style(a),()=>style(b))",
    );
}

#[test]
fn control_flow() {
    test_smallest(
        "export function run(a,b,c){attempt(a);attempt(b);function attempt(x){try{c(x)}catch{}}}",
        "export function run(a,b,c){try{c(a)}catch{}try{c(b)}catch{}}",
    );
    test_smallest(
        "export function run(a,b){function check(x){if(!x)throw x}check(a);check(b)}",
        "export function run(a,b){if(!a)throw a;if(!b)throw b}",
    );
    test_smallest(
        "export function run(a,b,c,d){function h(x){while(c(x))d(x)}h(a);h(b)}",
        "export function run(a,b,c,d){for(;c(a);)d(a);for(;c(b);)d(b)}",
    );
    test_smallest(
        "export function run(a,b,c){function attempt(x){try{c(x)}catch{}}attempt(a);attempt(b)}",
        "export function run(a,b,c){try{c(a)}catch{}try{c(b)}catch{}}",
    );
    test_smallest(
        "export function run(a,b){function fail(x){throw x}fail(a);fail(b)}",
        "export function run(a,b){throw a}",
    );
    test_smallest(
        "export function run(a,b){function check(x){if(!x)throw x}check(a());check(b())}",
        "export function run(a,b){function check(x){if(!x)throw x}check(a()),check(b())}",
    );
    test_smallest(
        "export function run(a,b){function check(x){if(!x)throw x}check(a);check(b);return check}",
        "export function run(a,b){function check(x){if(!x)throw x}return check(a),check(b),check}",
    );
}

#[test]
fn parameter_writes() {
    test_smallest(
        "export function run(a,b,c){function h(x){while(x--)c(x)}h(a);h(b)}",
        "export function run(a,b,c){for(;a--;)c(a);for(;b--;)c(b)}",
    );
    test_smallest(
        "export function run(a,b,c){function h(x){c(x++)}h(a);h(b)}",
        "export function run(a,b,c){c(a++),c(b++)}",
    );
    test_smallest(
        "export function run(a,b,c){function h(x){while(x--)c(x)}h(a);h(b);return a}",
        "export function run(a,b,c){function h(x){for(;x--;)c(x)}return h(a),h(b),a}",
    );
    test_smallest(
        "export function run(a,c){function h(x){while(x--)c(x)}h(a);h(a)}",
        "export function run(a,c){function h(x){for(;x--;)c(x)}h(a),h(a)}",
    );
}

#[test]
fn local() {
    test_smallest(
        "export function run(a,b,c,d){function h(x){let t=c(x);d(t,t)}h(a);h(b)}",
        "export function run(a,b,c,d){a=c(a),d(a,a),b=c(b),d(b,b)}",
    );
    test_smallest(
        "export function run(a,b,c,d){function h(x){x=c(x);d(x,x)}h(a);h(b)}",
        "export function run(a,b,c,d){a=c(a),d(a,a),b=c(b),d(b,b)}",
    );
    test_smallest(
        "export function run(a,b,c,d){function h(x){let t=c(x);d(t,t,x)}h(a);h(b)}",
        "export function run(a,b,c,d){function h(x){let t=c(x);d(t,t,x)}h(a),h(b)}",
    );
    test_smallest(
        "export function run(a,b,c,d){function h(x){let t=c(x);d(t,t)}h(a);h(b);return a}",
        "export function run(a,b,c,d){function h(x){let t=c(x);d(t,t)}return h(a),h(b),a}",
    );
}

#[test]
fn statement_prefix() {
    test_smallest(
        "export function run(a,b){function fail(x){throw x}return [fail(a),fail(b)]}",
        "export function run(a,b){throw a}",
    );
    test_smallest(
        "export function run(a,b,c){function h(x){c(x++)}return [h(a),h(b)]}",
        "export function run(a,b,c){return [void c(a++),void c(b++)]}",
    );
    test_smallest(
        "export function run(a,b){function check(x){if(!x)throw x}return check(a),check(b),1}",
        "export function run(a,b){if(!a)throw a;if(!b)throw b;return 1}",
    );
    test_same_smallest(
        "export function run(a,b,c){function fail(x){throw x}return [c(),fail(a),fail(b)]}",
    );
    test_same_smallest(
        "export function run(a,b,c){function fail(x){throw x}return [fail(a),c(),fail(b)]}",
    );
}

#[test]
fn nested_costs() {
    test_smallest(
        "export function run(a,b){function h(x){return x*x}for(let id of a)use(h(b),id);return h(b)}",
        "export function run(a,b){for(let id of a)use(b*b,id);return b*b}",
    );
    test_smallest(
        "export function run(init){var features=init();function get(name){return features[name]}return [key=>get(key),function(features){return function(names){var key=names[0];if(key){use(features);return get(key)}}}]}",
        "export function run(init){var _0=init();return [key=>_0[key],function(features){return function(names){var key=names[0];if(key)return use(features),_0[key]}}]}",
    );
    test_smallest(
        "export function run(table){const get=t=>t?table[t]:undefined;return [t=>{const v=get(t);return v?v.label:t},t=>{const v=get(t);return v?.gender}]}",
        "export function run(table){let get=t=>t?table[t]:void 0;return [t=>{let v=get(t);return v?v.label:t},t=>get(t)?.gender]}",
    );
}

#[test]
fn return_after_write() {
    test_smallest(
        "export function run(a,b){function h(x){return x++}return [h(a),h(b)]}",
        "export function run(a,b){return [a++,b++]}",
    );
    test_smallest(
        "export function run(a,b){function h(x){return ++x}return [h(a),h(b)]}",
        "export function run(a,b){return [++a,++b]}",
    );
    test_smallest(
        "export function run(a,b,c){function h(x){let t=c(x);return t+t}return [h(a),h(b)]}",
        "export function run(a,b,c){return [(a=c(a))+a,(b=c(b))+b]}",
    );
    test_same_smallest("export function run(a,b){function h(x){return x++}return [h(a),h(b),a]}");
}

#[test]
fn spread_and_bigint() {
    test_smallest("function copy(x){return {...x}}use(copy(a),copy(b))", "use({...a},{...b})");
    test_smallest(
        "function copy(x){return [...x]}use(copy(a()),copy(b()))",
        "use([...a()],[...b()])",
    );
    test_same_smallest("function copy(x,y){return {...x,y}}use(copy(a(),b()),copy(c(),d()))");
    test_smallest("function bit(x){return x&1n}use(bit(a),bit(b))", "use(a&1n,b&1n)");
}

#[test]
fn rest() {
    test_smallest(
        "function pack(...args){return args}use(pack(),pack(a(),b()))",
        "use([],[a(),b()])",
    );
    test_smallest(
        "export function run(a,b){function first(...args){return args[0]}return [first(a),first(b)]}",
        "export function run(a,b){return [a,b]}",
    );
    test_smallest(
        "function pack(x,...args){return [x,args]}use(pack(a()),pack(b(),c(),d()))",
        "use([a(),[]],[b(),[c(),d()]])",
    );
    test_same_smallest("function pair(...args){return [args,args]}use(pair(a()),pair(b()))");
    test_same_smallest("function pack(x=init(),...args){return [x,args]}use(pack(),pack(b()))");
}

#[test]
fn explicit_receiver() {
    test_smallest(
        "export function run(a,b){function inc(x){return x+1}return [inc.call(null,a),inc.call(this,b)]}",
        "export function run(a,b){return [a+1,b+1]}",
    );
    test_same_smallest("function inc(x){return this.n+x}use(inc.call(null,a),inc.call(null,b))");
    test_same_smallest("function inc(x){return x+1}use(inc.call(side(),a),inc.call(null,b))");
    test_same_smallest("function inc(x){return x+1}use(inc,inc.call(null,a),inc.call(null,b))");
    test_smallest(
        "function inc(x){return x+1}inc.call=other;use(inc.call(null,a),inc.call(null,b))",
        "function inc(x){return x+1}inc.call=other,use(inc.call(null,a),inc.call(null,b))",
    );
}

#[test]
fn unused_arguments() {
    test_smallest(
        "export function run(a,b,c,d){function first(x,y){return x}return [first(a,b()),first(c,d())]}",
        "export function run(a,b,c,d){return b(),d(),[a,c]}",
    );
    test_smallest(
        "export function run(a,b,c,d){function inc(x){return x+1}return [inc(a,c()),inc(b,d())]}",
        "export function run(a,b,c,d){return c(),[a+1,(d(),b+1)]}",
    );
    test_smallest(
        "export function run(a,b){function h(x){let t=x+1;return t&3}return [h(a),h(b)]}",
        "export function run(a,b){return [a+1&3,b+1&3]}",
    );
}
