type A = Array<string,>;
class C implements I<string,> {}
function f<T,>(x: T) {}
f<string,>("ok");
