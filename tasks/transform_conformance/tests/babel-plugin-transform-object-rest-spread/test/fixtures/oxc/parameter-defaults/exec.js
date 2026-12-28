function f({ a, ...x }, b = a, c = x.value) {
  return [b, c];
}
expect(f.length).toBe(1);
expect(f({ a: 42, value: 7 })).toEqual([42, 7]);
expect(f({ a: 42 }, null, false)).toEqual([null, false]);

const read = ({ key, ...rest }, { [key]: value } = rest) => value;
expect(read({ key: "x", x: 3 })).toBe(3);
expect(read({ key: "x" }, { x: 4 })).toBe(4);

const events = [];
const source = {
  get a() { events.push("a"); return 1; },
  get b() { events.push("b"); return 2; },
};
function ordered({ a, ...rest }, b = events.push("default"), c = rest.b) {
  return a + c;
}
expect(ordered(source)).toBe(3);
expect(events).toEqual(["a", "b", "default"]);

const outer = 3;
function shadow({ a, ...rest }, b = a + outer, get = () => rest.x) {
  let outer = 9;
  return [b, get(), get.name, outer];
}
expect(shadow({ a: 1, x: 2 })).toEqual([4, 2, "get", 9]);

const nested = ({ a, ...x }, b = ({ a }, c = a) => c) => b;
expect(nested({ a: 1 })({ a: 2 })).toBe(2);
const forward = (x = rest, { ...rest }) => x;
expect(() => forward(undefined, {})).toThrow(ReferenceError);

function redeclared({ a, ...rest }, b = a) {
  var b;
  return b;
}
expect(redeclared({ a: 42 })).toBe(42);

const trailing = ({ a, ...rest }, b = tail, ...tail) => b;
expect(() => trailing({})).toThrow(ReferenceError);

const self = 9;
function selfDefault({ ...self } = self) {
  return self;
}
expect(() => selfDefault()).toThrow(ReferenceError);

function patternDefault({ a = outer, ...rest }) {
  let outer = 7;
  return [a, outer];
}
expect(patternDefault({})).toEqual([3, 7]);

function valueRedeclaration({ value, ...rest }) {
  var value;
  return [value, rest];
}
expect(valueRedeclaration({ value: 1, extra: 2 })).toEqual([1, { extra: 2 }]);

function restRedeclaration({ value, ...rest }) {
  if (value) {
    var rest = { value };
  }
  return rest;
}
expect(restRedeclaration({ extra: 2 })).toEqual({ extra: 2 });
expect(restRedeclaration({ value: 1 })).toEqual({ value: 1 });

const nestedRedeclaration = ([{ value, ...rest }]) => {
  var rest;
  return rest;
};
expect(nestedRedeclaration([{ value: 1, extra: 2 }])).toEqual({ extra: 2 });
