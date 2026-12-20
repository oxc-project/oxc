// Assignment contexts.
var x;
x = async function () {};
let f;
f = async () => {};
let xp;
xp = async function (a) {};
let fp;
fp = async (a) => {};

// Declarations and object properties.
const declArrow = async () => {};
const declFunction = async function (a) {};
const declZero = async function () {};
lp = async function () {};
var lp;
const obj = {
  m: async function () {},
  mp: async function (a) {},
  arrow: async () => {},
  __proto__: async function (a) {},
};
const computed = {
  ["__proto__"]: async function (a) {},
  ["literal"]: async function (a) {},
};

// Logical assignments.
let p;
p ??= async function () {};
let q;
q ||= async () => {};
let r = 1;
r &&= async function (a) {};

// Default values and destructuring.
function withDefault(c = async function () {}) {
  return c;
}
function withDefaultArrow(c = async () => {}) {
  return c;
}
function withPatternDefault({ c = async function () {} } = {}) {
  return c;
}
const { k = async function () {} } = {};
const [l = async function () {}] = [];
let d;
({ d = async function () {} } = {});
let e;
[e = async function () {}] = [];
let h;
({ g: h = async function () {} } = {});
let j;
({ i: j = async () => {} } = {});

// Parenthesized expressions.
const pf = (async function (a) {});
const pa = (async (a) => {});
let px;
px = (async function (a) {});
let py;
py = ((async (a) => {}));

// Explicit function name must be kept.
let named;
named = async function explicit() {};

// Naming the wrapper must not shadow an outer binding referenced by the async function body.
let shadowed;
shadowed = async function () {
  return shadowed;
};

expect(x.name).toBe("x");
expect(x.length).toBe(0);
expect(f.name).toBe("f");
expect(xp.name).toBe("xp");
expect(xp.length).toBe(1);
expect(fp.name).toBe("fp");
expect(fp.length).toBe(1);
expect(declArrow.name).toBe("declArrow");
expect(declFunction.name).toBe("declFunction");
expect(declFunction.length).toBe(1);
expect(declZero.name).toBe("declZero");
expect(declZero.length).toBe(0);
expect(lp.name).toBe("lp");
expect(obj.m.name).toBe("m");
expect(obj.mp.name).toBe("mp");
expect(obj.arrow.name).toBe("arrow");
expect(Object.getPrototypeOf(obj).name).toBe("");
expect(Object.getOwnPropertyDescriptor(computed, "__proto__").value.name).toBe("__proto__");
expect(computed.literal.name).toBe("literal");
expect(p.name).toBe("p");
expect(q.name).toBe("q");
expect(r.name).toBe("r");
expect(withDefault().name).toBe("c");
expect(withDefaultArrow().name).toBe("c");
expect(withPatternDefault().name).toBe("c");
expect(k.name).toBe("k");
expect(l.name).toBe("l");
expect(d.name).toBe("d");
expect(e.name).toBe("e");
expect(h.name).toBe("h");
expect(j.name).toBe("j");
expect(pf.name).toBe("pf");
expect(pa.name).toBe("pa");
expect(px.name).toBe("px");
expect(py.name).toBe("py");
expect(named.name).toBe("explicit");
expect(shadowed.name).toBe("shadowed");

return (async () => {
  expect(await x()).toBeUndefined();
  expect(await shadowed()).toBe(shadowed);
})();