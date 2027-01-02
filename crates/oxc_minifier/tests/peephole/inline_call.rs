use oxc_span::SourceType;

use crate::{
    CompressOptions, test, test_options_with_iterations, test_same, test_same_options_source_type,
    test_same_smallest, test_smallest,
};

#[test]
fn direct_calls() {
    test_smallest(
        "function n(e){return void 0===e} use(n(a()),n(b()));",
        "use(a()===void 0,b()===void 0);",
    );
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
fn repeated_parameter_reads() {
    test_smallest(
        "export function run(a,b){function square(x){return x*x}return [square(a),square(b),square(4)]}",
        "export function run(a,b){return [a*a,b*b,16]}",
    );
    test_smallest(
        "export function run(a,b){const abs=x=>x<0?-x:x;return [abs(a),abs(b)]}",
        "export function run(a,b){return [a<0?-a:a,b<0?-b:b]}",
    );
    test_smallest(
        "export function run(a,b){function f(x,y){return x*y+x}return [f(a,next()),f(b,next())]}",
        "export function run(a,b){return [a*next()+a,b*next()+b]}",
    );
    test_smallest(
        "export function run(a,b){function square(x){return x*x}function g(x){return square(x)}return [square(a),g(a),g(b)]}",
        "export function run(a,b){return [a*a,a*a,b*b]}",
    );
    test_same_smallest("function f(x){return x*x} use(f(a.b),f(c.d))");
    test_same_smallest("function f(x){return x*x} use(f(a),f(b))");
    test_same_smallest("function f(x){return x===x} use(f({}),f({}))");
    test_smallest(
        "export function run(a,b){function f(x,y){return x*y+x}return [f(a,a=b),f(b,b=a)]}",
        "export function run(a,b){var tmp$1=a,tmp$2=a=b;return [tmp$1*tmp$2+tmp$1,(tmp$1=b,tmp$2=b=a,tmp$1*tmp$2+tmp$1)]}",
    );
    test_same_smallest(
        "function f(x){return x+x} use(f('abcdefghijklmnop'),f('qrstuvwxyzabcdef'))",
    );
}

#[test]
fn reordered_and_conditional_reads() {
    test_smallest(
        "export function run(a,b,c){function h(x,y,z){return z?y:x}return [h(a,b,c),h(b,a,c)]}",
        "export function run(a,b,c){return [c?b:a,c?a:b]}",
    );
    test_smallest("function h(x,y){return y-x}use(h(a(),1),h(2,b()))", "use(1-a(),b()-2)");
    test_smallest("function h(x,y){return x&&y}use(h(a(),1),h(b(),2))", "use(a()&&1,b()&&2)");
    test_smallest("function h(x,y){return x.p+y}use(h(a(),1),h(b(),2))", "use(a().p+1,b().p+2)");
    test_same_smallest("function h(x,y){return y||x}use(h(a(),1),h(b(),2))");
    test_same_smallest("function h(x,y){return x.p+y}use(h(a,b()),h(c,d()))");
    test_same_smallest("function h(x,y){return ~x&y}use(h(1,a()),h(2,b()))");
}

#[test]
fn unused_parameter_effects() {
    test_smallest(
        "export function run(a,b){function h(x,y){return x}return [h(a,f()),h(b,g())]}",
        "export function run(a,b){return f(),g(),[a,b]}",
    );
    test_smallest(
        "function h(x,y){return y}use(h(a(),b()),h(c(),d()))",
        "use((a(),b()),(c(),d()))",
    );
    test_smallest(
        "function h(x,y){return 1}use(h(a(),b()),h(c(),d()))",
        "use((a(),b(),1),(c(),d(),1))",
    );
    test_smallest(
        "function h(x,y){return y}use(h(0,o.m)(),h(1,p.m)())",
        "use((0,o.m)(),(0,p.m)())",
    );
    test_same_smallest("function h(x,y){return x}use(h(a(),b()),h(c(),d()))");
    test_same_smallest("function h(x,y){return x*x}use(h(a(),0),h(b(),1))");
    test_same_smallest("function h(x,y){return y}use(h(0,()=>{}));export const a=h(1,()=>{})");
}

#[test]
fn argument_order() {
    let long = "a".repeat(65);
    test_smallest(
        &format!("function f(x,y){{return y-x}}use(f('{long}',a()),f('{long}',b()))"),
        &format!("use(a()-'{long}',b()-'{long}')"),
    );
    for expr in ["~x & y", "y - x", "x && y", "x.p + y", "x + x", "x + captured", "this.x + y"] {
        test_same_smallest(&format!("function f(x,y){{return {expr}}} use(f(a(),b()),f(c(),d()))"));
    }
    test_same_smallest("function f(x){return x+x} use(f(a()),f(b()))");
    test_same_smallest("function f(x){return x} use(f(...a),f(b,c()))");
    test_same_smallest("function f(x=init()){return x} use(f(a),f(b))");
    test_same_smallest("function f({x}){return x} use(f(a),f(b))");
    test_same_smallest("function f(x){return typeof x} use(f(missing),f(other))");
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
        "function f(x,y){return x.length}use(f,f,f(a,'x'),f(b,'xy'))",
        "function f(x,y){return x.length}use(f,f,f(a,'x'),b.length)",
    );
    test_smallest(
        "function f(x,y){return x.length}use(f,f,f(a,log()),f(b,'unused'))",
        "function f(x,y){return x.length}use(f,f,f(a,log()),b.length)",
    );
    test_smallest(
        "function f(x){return x+(12345678-12345677)} use(f(a),f(b),f(c),f(d),f(e),f(g))",
        "use(a+1,b+1,c+1,d+1,e+1,g+1)",
    );
    test_options_with_iterations(
        "function has(x){return x!=null} use(has(a),has(b),has(c),has(d))",
        "use(a!=null,b!=null,c!=null,d!=null)",
        2,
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
fn captured_and_global_reads() {
    test_options_with_iterations(
        "export function parse(flags){function has(mask){return (flags&mask)!==0}return [has(8192),has(131072)]}",
        "export function parse(flags){return [!!(flags&8192),!!(flags&131072)]}",
        2,
        &CompressOptions::default(),
    );
    test_smallest(
        "export function distances(a,b,origin){function distance(x){return Math.abs(x-origin)}return [distance(a),distance(b)]}",
        "export function distances(a,b,origin){return [Math.abs(a-origin),Math.abs(b-origin)]}",
    );
    test_smallest("function f(){return g()} console.log(f(),f())", "console.log(g(),g())");
    test_smallest(
        "function get(){return missing}use(typeof get(),typeof get())",
        "use(typeof (0,missing),typeof (0,missing))",
    );
    test_smallest(
        "export function run(a,b,c){function sub(x){return x-a}return [sub(a=b),sub(a=c)]}",
        "export function run(a,b,c){return [(a=b)-a,(a=c)-a]}",
    );
    test_smallest(
        "export function run(obj,a,b){function f(x){return obj.read(x)}return [f(a),f(b)]}",
        "export function run(obj,a,b){return [obj.read(a),obj.read(b)]}",
    );
    test_same_smallest(
        "export function run(table,a,b){function get(x){return table[x]}return [get(a),get(b)]}",
    );
    test_same_smallest(
        "function get(){return value}export function run(value){return [get(),get()]}",
    );
    test_same_smallest(
        "export function run(a,b,c){function sub(x){return a-x}return [sub(a=b),sub(a=c)]}",
    );
    test_same_smallest("function f(x){return g(x)}use(f(a()),f(b()))");
    test_same_smallest(
        "export function run(value){function get(){return value}return value=>[get(),get()]}",
    );
}

#[test]
fn captured_writes() {
    test_smallest(
        "export function run(a,b){let n;function set(x){return n??=x}return [set(a),set(b),n]}",
        "export function run(a,b){let n;return [n??=a,n??=b,n]}",
    );
    test_smallest(
        "export function run(a,b){let n=0;function add(x){return n+=x}return [add(a),add(b),n]}",
        "export function run(a,b){let n=0;return [n+=a,n+=b,n]}",
    );
    test_smallest(
        "export function run(a,b){let n=0;function set(x){return n=x}return [set(a),set(b),n]}",
        "export function run(a,b){let n=0;return [n=a,n=b,n]}",
    );
    test_smallest(
        "export function run(n){function next(){return n++}return [next(),next(),n]}",
        "export function run(n){return [n++,n++,n]}",
    );
    test_smallest(
        "export function run(n){function next(){return ++n}return [next(),next(),n]}",
        "export function run(n){return [++n,++n,n]}",
    );
    test_smallest(
        "export function run(a,b){let n=0;function add(x){return n+=x,n*2}return [add(a),add(b),n]}",
        "export function run(a,b){let n=0;return [(n+=a)*2,(n+=b)*2,n]}",
    );
    test_smallest(
        "export function run(a,b){const o={};function set(x){return o.p=x}return [set(a),set(b),o.p]}",
        "export function run(a,b){let o={};return [o.p=a,o.p=b,o.p]}",
    );
    test_smallest(
        "export function run(o){function next(){return o.p++}return [next(),next()]}",
        "export function run(o){return [o.p++,o.p++]}",
    );
}

#[test]
fn optional_access_and_typeof() {
    test_smallest(
        "export function run(a,b){function get(x){return x?.p}return [get(a)(),get(b)()]}",
        "export function run(a,b){return [(0,a?.p)(),(0,b?.p)()]}",
    );
    test_smallest(
        "export function run(a,b){function get(x){return x?.p}return [get(a).q,get(b).q]}",
        "export function run(a,b){return [(a?.p).q,(b?.p).q]}",
    );
    test_smallest(
        "export function run(a,b){function type(x){return typeof x}return [type(a),type(b)]}",
        "export function run(a,b){return [typeof a,typeof b]}",
    );
}

#[test]
fn unsafe_write_targets_and_argument_order() {
    test_same_smallest(
        "export function run(n){function next(){return ++n}return ()=>[next(),next()]}",
    );
    test_same_smallest(
        "export function run(a,b){const n=0;function add(x){return n+=x}return [add(a),add(b),n]}",
    );
    test_smallest(
        "export function run(a,b){let n;function set(x){return n??=x}return [set(next()),set(next()),n]}",
        "export function run(a,b){var tmp$1;let n;return tmp$1=next(),[n??=tmp$1,(tmp$1=next(),n??=tmp$1),n]}",
    );
    test_smallest(
        "export function run(a,b){function add(x){return a+=x}return [add(a=b),add(a=b),a]}",
        "export function run(a,b){var tmp$1=a=b;return[a+=tmp$1,(tmp$1=a=b,a+=tmp$1),a]}",
    );
    test_same_smallest(
        "export function run(a){function inc(){return ++a}return a=>[inc(),inc(),a]}",
    );
    test_same_smallest(
        "export function run(a,b){function inc(x){return value+=x}return [inc(a),inc(b)]}",
    );
    test_smallest(
        "export function run(a,b){function inc(x){return a+=x}return [inc(a),inc(a),a]}",
        "export function run(a,b){var tmp$1=a;return[a+=tmp$1,(tmp$1=a,a+=tmp$1),a]}",
    );
    test_smallest(
        "export function run(a,b){function inc(x){return a+=x}return [inc(next()),inc(next()),a]}",
        "export function run(a,b){var tmp$1=next();return[a+=tmp$1,(tmp$1=next(),a+=tmp$1),a]}",
    );
}

#[test]
fn evaluate_multi_use_arguments_once() {
    test_smallest(
        "export function run(){function f(x,y){return x+x}return [f(a(),b()),f(c(),d())]}",
        "export function run(){var tmp$1=a();return b(),[tmp$1+tmp$1,(tmp$1=c(),d(),tmp$1+tmp$1)]}",
    );
    test_smallest(
        "export function run(){function f(tmp$1,width){return width*width}return [f(a(),b()),f(c(),d())]}",
        "export function run(){var tmp$$1;return a(),[(tmp$$1=b())*tmp$$1,(c(),(tmp$$1=d())*tmp$$1)]}",
    );
    test_smallest(
        "export function run(){function sq(x){return x*x}return [sq(a()),sq(b())]}",
        "export function run(){var tmp$1;return [(tmp$1=a())*tmp$1,(tmp$1=b())*tmp$1]}",
    );
    test_smallest(
        "export function run(){function sub(x,y){return y-x}return [sub(a(),b()),sub(c(),d())]}",
        "export function run(){var tmp$1=a();return [b()-tmp$1,(tmp$1=c(),d()-tmp$1)]}",
    );
    test_smallest(
        "export function run(o){function sq(x){return x*x}return [sq(o.a),sq(o.b)]}",
        "export function run(o){var tmp$1;return [(tmp$1=o.a)*tmp$1,(tmp$1=o.b)*tmp$1]}",
    );
    test_same_smallest(
        "export function run(){function sq(x){return x*x}return [sq(a()),sq(b()),sq]}",
    );
    test_same_smallest(
        "export function run(){function sq(x){return x*x}return [sq(a()),()=>sq(b())]}",
    );
    test_same_smallest(
        "export function run(){function sq(x){return x*x}return [sq(a()),sq(...b)]}",
    );
    test_same_smallest(
        "export function run(){function sq(x){return x*x}return [sq(a()),sq(()=>0)]}",
    );
}

#[test]
fn nested_argument_temporaries() {
    test_smallest(
        "export function run(){function f(x,y){return x+x}function g(z){return z*z}return [f(a(),g(b())),f(c(),g(d()))]}",
        "export function run(){var tmp$1=a(),tmp$2;return (tmp$2=b())*tmp$2,[tmp$1+tmp$1,(tmp$1=c(),(tmp$2=d())*tmp$2,tmp$1+tmp$1)]}",
    );
    test_same_smallest(
        "export function run(){function f(x,y){return x+x}return f(a(),f(b(),c()))}",
    );
    test_smallest(
        "export function run(){function f(x){return x+x}function g(a,b){return b-a}return [g(a(),b()),f(x()),f(y()),g]}",
        "export function run(){var tmp$1;function g(a,b){return b-a}return [g(a(),b()),(tmp$1=x())+tmp$1,(tmp$1=y())+tmp$1,g]}",
    );
    test_smallest(
        "export function run(){function f(x){return x+x}function g(a,b){return b-a}return [g(a(),f(x())),f(y()),g]}",
        "export function run(){var tmp$1;function g(a,b){return b-a}return [g(a(),(tmp$1=x())+tmp$1),(tmp$1=y())+tmp$1,g]}",
    );
    test_smallest(
        "export function run(){function sq(x){return x*x}return [sq(sq(a())),sq(b())]}",
        "export function run(){var tmp$1;return [(tmp$1=(tmp$1=a())*tmp$1)*tmp$1,(tmp$1=b())*tmp$1]}",
    );
    test_smallest(
        "export function run(){function sq(x){return x*x}function dbl(y){return y+y}return [sq(dbl(a())),dbl(sq(b()))]}",
        "export function run(){var tmp$1;return [(tmp$1=(tmp$1=a())+tmp$1)*tmp$1,(tmp$1=(tmp$1=b())*tmp$1)+tmp$1]}",
    );
    test_smallest(
        "export function run(){function sq(x){return x*x}function sub(x,y){return y-x}return [sub(a(),sq(b())),sub(c(),sq(d()))]}",
        "export function run(){var tmp$1=a(),tmp$2;return [(tmp$2=b())*tmp$2-tmp$1,(tmp$1=c(),(tmp$2=d())*tmp$2-tmp$1)]}",
    );
    test_same_smallest(
        "export function run(){function sub(x,y){return y-x}return sub(a(),sub(b(),c()))}",
    );
}

#[test]
fn standalone_throw_guards() {
    test_smallest(
        "export function run(a,b){function h(x){if(!x)throw x}h(a);a=b;h(a)}",
        "export function run(a,b){if(!a||!(a=b))throw a}",
    );
    test_smallest(
        "export function run(a,b){function h(x){if(!x)throw 1}h(a);a=b;h(a)}",
        "export function run(a,b){function h(x){if(!x)throw 1}h(a),a=b,h(a)}",
    );
    test_smallest(
        "export function run(a,b){function check(x){if(!x)throw x}check(a);check(b);return b}",
        "export function run(a,b){if(!a)throw a;if(!b)throw b;return b}",
    );
    test_smallest(
        "export function run(a,b){check(a);function check(x){if(x)throw x}return b}",
        "export function run(a,b){if(a)throw a;return b}",
    );
    test_smallest(
        "export function run(a,b){function check(x){if(x)throw x}check(a);check(b);return check}",
        "export function run(a,b){function check(x){if(x)throw x}return check(a),check(b),check}",
    );
    test_smallest(
        "export function run(a,b){function check(x){if(x)throw x}check(a);check(b);check(a);check(b)}",
        "export function run(a,b){function check(x){if(x)throw x}check(a),check(b),check(a),check(b)}",
    );
    test_smallest(
        "export function run(a){function check(x){if(x)throw x}check(a);check(read())}",
        "export function run(a){function check(x){if(x)throw x}check(a),check(read())}",
    );
}

#[test]
fn repeated_statement_helpers() {
    test_smallest(
        "export function run(a,b,record){function check(x){if(!x)throw x;record(x)}check(a);check(b)}",
        "export function run(a,b,record){if(!a)throw a;if(record(a),!b)throw b;record(b)}",
    );
    test_smallest(
        "export function run(a,b){h(a);function h(x){if(x<0)throw x;log(x)}h(b)}",
        "export function run(a,b){if(a<0)throw a;if(log(a),b<0)throw b;log(b)}",
    );
    test_smallest(
        "export function run(a,b){function h(x){log(x);save(x)}h(a);h(b)}",
        "export function run(a,b){log(a),save(a),log(b),save(b)}",
    );
    test_smallest(
        "export function run(a,b){let c=0;function h(x){c+=x;log(c)}h(a);h(b);return c}",
        "export function run(a,b){let c=0;return c+=a,log(c),c+=b,log(c),c}",
    );
    test_smallest(
        "export function run(a,b,log){function h(x){a=b;log(x)}h(a);h(b)}",
        "export function run(a,b,log){function h(x){a=b,log(x)}h(a),h(b)}",
    );
    test_smallest(
        "export function run(a,b){function h(x){log(x);save(x)}h(a);h(read())}",
        "export function run(a,b){function h(x){log(x),save(x)}h(a),h(read())}",
    );
    test_smallest(
        "export function run(a,b){function h(x){log(x);save(x)}h(a);h(b);return h}",
        "export function run(a,b){function h(x){log(x),save(x)}return h(a),h(b),h}",
    );
    test_smallest(
        "export function run(a,b){function h(x){if(x<0)throw Error();record(x)}h(a);h(b)}",
        "export function run(a,b){function h(x){if(x<0)throw Error();record(x)}h(a),h(b)}",
    );
}

#[test]
fn multi_parameter_statement_helpers() {
    test_smallest(
        "export function run(a,b){function h(x,y){if(!x)throw y;log(x)}h(a,\"missing\");h(b,\"invalid\")}",
        "export function run(a,b){if(!a)throw \"missing\";if(log(a),!b)throw \"invalid\";log(b)}",
    );
    test_smallest(
        "export function run(a,b){function h(x,y,z){if(x)throw y;log(z)}h(a,b,0);h(b,a,1)}",
        "export function run(a,b){if(a)throw b;if(log(0),b)throw a;log(1)}",
    );
    test_smallest(
        "export function run(a,b){function h(x,y){if(x)throw x;if(y)throw y}h(a,b);h(b,a)}",
        "export function run(a,b){if(a)throw a;if(b)throw b;if(a)throw a}",
    );
    test_smallest(
        "export function run(a,b){function h(x,y){if(x)log(y);if(y)throw x}h(a,b);h(b,a)}",
        "export function run(a,b){if(a&&log(b),b)throw a;if(b&&log(a),a)throw b}",
    );
    test_smallest(
        "export function run(a,b){function h(x,y){if(x)log(y);else say(x)}h(a,b);h(b,a)}",
        "export function run(a,b){a?log(b):say(a),b?log(a):say(b)}",
    );
    test_smallest(
        "export function run(a,b){function h(x,y){if(x)throw y;else log(x)}h(a,b);h(b,a)}",
        "export function run(a,b){if(a)throw b;if(log(a),b)throw a;log(b)}",
    );
}

#[test]
fn preserve_statement_helper_calls() {
    test_smallest(
        "export function run(a,b){function h(x,y){if(x)throw y}h(a,read());h(b,a)}",
        "export function run(a,b){function h(x,y){if(x)throw y}h(a,read()),h(b,a)}",
    );
    test_smallest(
        "export function run(a,b){function h(x,y){if(x)throw y}h(a,b);a=b;h(b,a)}",
        "export function run(a,b){function h(x,y){if(x)throw y}h(a,b),a=b,h(b,a)}",
    );
    test_smallest(
        "export function run(a,b){function h(x,y){if(x)throw y}h(a,b);h(b)}",
        "export function run(a,b){function h(x,y){if(x)throw y}h(a,b),h(b)}",
    );
    test_smallest(
        "export function run(a,b){function h(x,y){if(x)throw y}h(a,b);h(...b)}",
        "export function run(a,b){function h(x,y){if(x)throw y}h(a,b),h(...b)}",
    );
    test_smallest(
        "export function run(a,b){function h(x,y){if(x)throw y}h(a,b);h(b,a);return h}",
        "export function run(a,b){function h(x,y){if(x)throw y}return h(a,b),h(b,a),h}",
    );
    test_smallest(
        "export function run(a,b){function h(x,y){if(x)throw y}h(a,b);h(b,a);h(a,b);h(b,a);h(a,b)}",
        "export function run(a,b){function h(x,y){if(x)throw y}h(a,b),h(b,a),h(a,b),h(b,a),h(a,b)}",
    );
    test_smallest(
        "export function run(a,b){function h(x,y){log(y,y)}h(a,\"this is very long\");h(b,\"this is very long\")}",
        "export function run(a,b){function h(x,y){log(y,y)}h(a,\"this is very long\"),h(b,\"this is very long\")}",
    );
}

#[test]
fn missing_arguments() {
    test_smallest(
        "export function run(a,b){function h(x){return x===undefined?0:x}return [h(),h(b)]}",
        "export function run(a,b){return [0,b===void 0?0:b]}",
    );
    test_smallest(
        "export function run(a,b){function h(x,y){return x+y}return [h(effect(a)),h(a,b)]}",
        "export function run(a,b){return [effect(a)+void 0,a+b]}",
    );
    test_smallest(
        "export function run(a){function h(x){return x}return [h(),h(a)]}",
        "export function run(a){return [void 0,a]}",
    );
}

#[test]
fn extra_arguments() {
    test_smallest(
        "export function run(a,b){function h(x){return x+1}return [h(a,effect(b)),h(b,effect(a))]}",
        "export function run(a,b){return effect(b),[a+1,(effect(a),b+1)]}",
    );
    test_same_smallest(
        "export function run(a,b){function h(x){return x+1}return [h(effect(a),effect(b)),h(b,effect(a))]}",
    );
    test_smallest(
        "export function run(a,b){function h(x){return x}return [h(a,a=b),h(b,a=b)]}",
        "export function run(a,b){return [function(x){return x}(a,a=b),(a=b,b)]}",
    );
    test_smallest(
        "export function run(a,b){function h(x){return x}return [h(a,...b),h(b,1)]}",
        "export function run(a,b){return [function(x){return x}(a,...b),b]}",
    );
}

#[test]
fn modified_parameters() {
    test_smallest(
        "export function run(a,b){function inc(x){return ++x}return [inc(a),inc(b)]}",
        "export function run(a,b){var tmp$1=a;return [++tmp$1,(tmp$1=b,++tmp$1)]}",
    );
    test_smallest(
        "export function run(a,b){function h(x){return ++x}return [h(effect(a)),h(effect(b)),a,b]}",
        "export function run(a,b){var tmp$1=effect(a);return [++tmp$1,(tmp$1=effect(b),++tmp$1),a,b]}",
    );
    test_smallest(
        "export function run(a,b){function h(x){return x++ + x}return [h(a),h(b),a,b]}",
        "export function run(a,b){var tmp$1=a;return [tmp$1++ + tmp$1,(tmp$1=b,tmp$1++ + tmp$1),a,b]}",
    );
    test_smallest(
        "export function run(a,b){function h(x){return x+=1}return [h(a),h(b)]}",
        "export function run(a,b){return [a+1,b+1]}",
    );
    test_same_smallest("export function run(a,b){function h(x){return ++x}return [h(a),h(b),h]}");
}

#[test]
fn optional_calls() {
    test_smallest(
        "export function run(a,b){function h(x){return x*x}return [h?.(a),h?.(b)]}",
        "export function run(a,b){return [a*a,b*b]}",
    );
    test_smallest(
        "export function run(a){function h(x){return unknown(x)}return [h,h?.(a)?.p,h?.name]}",
        "export function run(a){function h(x){return unknown(x)}return [h,h(a)?.p,h.name]}",
    );
    test_same_smallest(
        "export function run(a){function h(x){return x}return a&&(h=null),h?.(effect())}",
    );
    test_same_smallest("export function run(s){function h(){}return eval(s),h?.(effect())}");
}

#[test]
fn temporary_calls_in_loop() {
    test_smallest(
        "export function run(n){function sq(x){return x*x}let s=0;for(let i=0;i<n;i++)s+=sq(f(i))+sq(g(i));return s}",
        "export function run(n){var tmp$1;let s=0;for(let i=0;i<n;i++)s+=(tmp$1=f(i))*tmp$1+(tmp$1=g(i))*tmp$1;return s}",
    );
    test_same_smallest(
        "export function run(n){function sq(x){return x*x}for(let i=0;i<n;i++)use(sq(f(i)),()=>sq(g(i)))}",
    );
}

#[test]
fn last_call_after_direct_substitution() {
    test_smallest(
        "export function run(a,b){function h(x,y){return x.p+y}return [h(null,effect(a)),h({p:a},b)]}",
        "export function run(a,b){var tmp$2=effect(a);return [null.p+tmp$2,a+b]}",
    );
    test_smallest(
        "export function run(a){function h(x){return x*x}let s=0;for(let i=0;i<3;i++)s+=h(effect(i));return s+h(a)}",
        "export function run(a){var tmp$1;let s=0;for(let i=0;i<3;i++)s+=(tmp$1=effect(i))*tmp$1;return s+a*a}",
    );
}

#[test]
fn array_results() {
    test_smallest(
        "export function run(){function pair(x){return [x,x]}return [pair({}),pair({})]}",
        "export function run(){var tmp$1={};return [[tmp$1,tmp$1],(tmp$1={},[tmp$1,tmp$1])]}",
    );
    test_smallest(
        "function h(x,y){return [x,y]}use(h(a(),b()),h(c(),d()))",
        "use([a(),b()],[c(),d()])",
    );
    test_same_smallest("function h(x){return [...x,x]}use(h(a()),h(b()))");
    test_same_smallest("function h(x){return [x,,x]}use(h(a()),h(b()))");
}

#[test]
fn optional_calls_on_lexical_bindings() {
    test_smallest(
        "export function run(a,b){const h=function(x){return x*x};return [h?.(a),h?.(b)]}",
        "export function run(a,b){return [a*a,b*b]}",
    );
    test_smallest(
        "export function run(a,b){const h=x=>x*x;return [h?.(a),h?.(b)]}",
        "export function run(a,b){return [a*a,b*b]}",
    );
    test_smallest(
        "export function run(){const f=function(x){return unknown(x)},g=x=>unknown(x);return [f,g,f?.(first())?.p,g?.(second())?.[key()]]}",
        "export function run(){let f=function(x){return unknown(x)},g=x=>unknown(x);return [f,g,f(first())?.p,g(second())?.[key()]]}",
    );
    test_same_smallest(
        "export function run(a){let h=x=>x*x;return [h,/* @__NOINLINE__ */ h?.(a)]}",
    );
    test_same_smallest("export function run(a){let h=x=>x;return a&&(h=null),h?.(effect())}");
    test_same_smallest("export function run(s){let h=x=>x;return eval(s),h?.(effect())}");
    test_same_smallest(
        "export function run(){let a=read();var h=()=>42;function read(){return h?.(effect())}return [a,read()]}",
    );
    test_smallest(
        "export function run(){const h=x=>x;return [h,h?.name,h=>h?.(effect())]}",
        "export function run(){let h=x=>x;return [h,h.name,h=>h?.(effect())]}",
    );
}

#[test]
fn captured_property_write_after_arguments() {
    test_smallest(
        "export function run(a,b){let old={},o=old;function h(x){return o.p=x}return [h(a),h((o={},b)),old.p,o.p]}",
        "export function run(a,b){var tmp$1;let old={},o=old;return tmp$1=a,[o.p=tmp$1,(tmp$1=(o={},b),o.p=tmp$1),old.p,o.p]}",
    );
    test_same_smallest(
        "export function run(o){function h(x){return o.p=x}return [h(first()),o=>h(second())]}",
    );
    test_same_smallest(
        "export function run(o){function h(x){return o.p=x}return [h(first()),h(second()),h]}",
    );
}

#[test]
fn detached_parameter_calls() {
    test_smallest(
        "export function run(a,b){let o={p:a,m(){return this===o}};function h(x){return x()}return [h(o.m),h(o.m)]}",
        "export function run(a,b){let o={p:a,m(){return this===o}};return [(0,o.m)(),(0,o.m)()]}",
    );
    test_smallest(
        "export function run(o,k){function invoke(f){return f()}return [invoke(o[k]),invoke(o?.m),invoke(eval)]}",
        "export function run(o,k){return [(0,o[k])(),(0,o?.m)(),(0,eval)()]}",
    );
}

#[test]
fn explicit_call_without_receiver_reads() {
    test_smallest(
        "export function run(a,b){function h(x){return x+1}return [h.call(null,a),h.call(null,b)]}",
        "export function run(a,b){return [a+1,b+1]}",
    );
    test_smallest(
        "export function run(a,b){function h(x){return x+1}return [h.call(effect(),a),h.call(effect(),b)]}",
        "export function run(a,b){return effect(),[a+1,(effect(),b+1)]}",
    );
    test_same_smallest(
        "export function run(a,b){function h(x){return x+1}return h.call=(_,x)=>x-1,[h.call(null,a),h.call(null,b)]}",
    );
    test_same_smallest(
        "export function run(a,b){function h(x){return x+1}return expose(h),[h.call(null,a),h.call(null,b)]}",
    );
    test_same_smallest(
        "export function run(a,b){function h(x){return x+1}return [h.call(null,...a),h.call(null,...b)]}",
    );
}

#[test]
fn explicit_receiver_reads() {
    test_smallest(
        "export function run(a,b){function h(x){return this.p+x}return [h.call({p:a},b),h.call({p:b},a)]}",
        "export function run(a,b){return [a+b,b+a]}",
    );
    test_smallest(
        "export function run(){function h(){return this}return [h.call(null),h.call(0),h.call()]}",
        "export function run(){return [null,0,void 0]}",
    );
    test_smallest(
        "export function run(o){function h(){return this}return [h.call(o.m)(),h.call(o.n)()]}",
        "export function run(o){return [(0,o.m)(),(0,o.n)()]}",
    );
    test_same_smallest(
        "export function run(a,b){function h(x){return this.p+x}return [h.call(obj(),effect(a)),h.call(obj(),effect(b))]}",
    );
    test_same_smallest(
        "export function run(a,b){function h(){return this===this}return [h.call(effect(a)),h.call(effect(b))]}",
    );
    test_same_smallest(
        "export function run(){function h(){return typeof this}return [h.call(missing),h.call(other)]}",
    );
    test_same_options_source_type(
        "function h(){return this}use(h.call(null),h.call(0))",
        SourceType::cjs(),
        &CompressOptions::smallest(),
    );
}

#[test]
fn snapshot_before_captured_assignment() {
    test_smallest(
        "export function run(a,b){let n=b;function h(x){return n+=x}return b&&h(effect(a))}",
        "export function run(a,b){var x$1;let n=b;return b&&(x$1=effect(a),n+=x$1)}",
    );
}

#[test]
fn inline_unexposed_object_method() {
    test_smallest(
        "export function run(a,b){const o={m(x){return x*x}};return [o.m(a),o.m(b)]}",
        "export function run(a,b){return [a*a,b*b]}",
    );
    test_same_smallest(
        "export function run(a,b){let o={m(x){return this+x}};return [o.m(a),o.m(b)]}",
    );
    test_same_smallest(
        "export function run(a,b){let o={m(x){return x*x}};return [o.m(a),change(o),o.m(b)]}",
    );
    test_same_smallest(
        "export function run(a,b){let o={m(x){return x*x}};return [o.m(a),o.m=next(),o.m(b)]}",
    );
    test_same_smallest("export function run(a,b){let o={m(x){return x*x}};return [o.m(a),o.n(b)]}");
}

#[test]
fn inline_comparison_chain() {
    test_smallest(
        "export function run(a,b){function cmp(x,y){return x<y?-1:x>y?1:x>=y?0:NaN}return [cmp(a,b),cmp(b,a)]}",
        "export function run(a,b){return [a<b?-1:a>b?1:a>=b?0:NaN,b<a?-1:b>a?1:b>=a?0:NaN]}",
    );
}
