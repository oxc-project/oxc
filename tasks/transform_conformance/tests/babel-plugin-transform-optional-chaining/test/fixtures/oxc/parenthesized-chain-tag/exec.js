let receiver;
const first = {
  get tag() {
    receiver = null;
    return function (strings, value) {
      return [this === first, strings.raw, value];
    };
  },
};

receiver = first;
expect((receiver?.tag)`a${1}b`).toEqual([true, ["a", "b"], 1]);

function read(value = (receiver?.["tag"])`c${2}d`) {
  return value;
}
receiver = first;
expect(read()).toEqual([true, ["c", "d"], 2]);

let count = 0;
expect(() => (receiver?.tag)`${++count}`).toThrow(TypeError);
expect(() => (({ tag: 0 })?.tag)`${++count}`).toThrow(TypeError);
expect(count).toBe(2);
