function read(
  first = eval("var fromLeft = 1") ?? 2,
  second = getNull() ?? eval("var fromRight = 3; 4"),
  later = fromLeft,
  capture = () => fromRight,
) {
  var fromRight = 5;
  return [first, second, later, capture(), fromLeft, fromRight];
}

function getNull() {
  return null;
}

expect(read()).toEqual([2, 4, 1, 3, 1, 5]);
