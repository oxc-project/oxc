let calls = 0;
function getObject() {
  const id = ++calls;
  return {
    id,
    get method() {
      if (id === 1) check();
      return function () { return this.id; };
    },
  };
}

function check(
  first = () => 0,
  value = eval("var fromRead = 1; ({ x: 2 })")?.x,
  deleted = delete eval("var fromDelete = 3; ({ x: 4 })")?.x,
  later = fromRead,
  receiver = getObject()?.method?.(),
) {
  return [value, deleted, later, fromDelete, receiver];
}

expect(check()).toEqual([2, true, 1, 3, 1]);
