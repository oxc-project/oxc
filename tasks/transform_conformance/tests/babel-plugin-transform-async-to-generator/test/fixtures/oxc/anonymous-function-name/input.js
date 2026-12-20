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