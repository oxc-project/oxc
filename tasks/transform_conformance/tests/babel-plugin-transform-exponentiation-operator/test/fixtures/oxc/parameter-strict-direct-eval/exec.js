function check(create) {
  let active = false;
  const objects = [{ x: 2 }, { x: 3 }];
  const getObject = () => objects[active ? 1 : 0];
  const getKey = () => {
    if (!active) {
      active = true;
      run();
      active = false;
    }
    return "x";
  };
  const run = create(getObject, getKey);
  run();
  expect(objects.map((object) => object.x)).toEqual([4, 9]);
}

check((getObject, getKey) => {
  class C {
    field = eval("1");
    constructor(value = (getObject()[getKey()] **= 2)) {}
  }
  return () => new C();
});

check((getObject, getKey) => {
  "use strict";
  return function (first = eval("1"), value = (getObject()[getKey()] **= 2)) {};
});
