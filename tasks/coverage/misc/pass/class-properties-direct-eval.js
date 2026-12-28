// A direct `eval` marks its scope and every ancestor scope. Field initializers and static blocks
// move out of the class body, so the scopes they move into need the mark, and the class loses it.

// Instance field initializers move into the constructor.
class A1 { x = eval("1"); }
class A2 { x = eval("1"); constructor() { foo(); } }
class A3 { x = () => eval("1"); }
class A4 { x = function () { return () => eval("1"); }; }
class A5 { #x = eval("1"); }
class A6 { x = eval("1"); y = () => 1; z = () => {}; constructor(foo) { foo(); } }
class A7 { [eval("1")] = 1; }
class A8 { x = class { y = eval("1"); }; }

// `super()` is not a top-level statement, so the initializers move into a `_super` function.
class B1 extends S { x = eval("1"); }
class B2 extends S { x = eval("1"); constructor() { super(); } }
class B3 extends S { x = eval("1"); constructor() { foo(super()); } }
class B4 extends S { x = eval("1"); constructor(y = super()) { foo(y); } }
class B5 extends S { x = () => eval("1"); constructor(y = super()) { super(); } }

// Only another member contains `eval`, so the constructor is not marked.
class C1 { x = 1; method() { eval("1"); } }
class C2 { x = () => 1; static { eval("1"); } }
class C3 { x = eval?.("1"); }

// Static initializers and static blocks move out of the class.
class D1 { static x = eval("1"); }
class D2 { static x = () => eval("1"); }
class D3 { static { eval("1"); } }
class D4 { static { { eval("1"); } foo(); } }
class D5 { static { const y = eval("1"); foo(y); } }
class D6 { static #x = eval("1"); }
class D7 { static x = eval("1"); method() { eval("1"); } }
class D8 { static [eval("1")] = 1; }
class D9 extends eval("S") { static x = 1; }
foo(class { static x = eval("1"); });
foo(class { static { eval("1"); foo(); } });
foo(class E1 { static x = class { static y = eval("1"); }; });
