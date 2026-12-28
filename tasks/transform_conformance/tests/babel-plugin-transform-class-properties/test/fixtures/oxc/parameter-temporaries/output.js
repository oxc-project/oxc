var _Class2, _Class4;
const pick = ({ [(_Class2 = (0, class {}), babelHelpers.defineProperty(_Class2, "key", "x"), _Class2).key]: value }) => value;
function outer(_Class) {
  {
    var _Class3;
    let _key;
    function inner(C = (_key = key(), _Class3 = class C {}, babelHelpers.defineProperty(_Class3, _key, _Class), _Class3)) {
      var _Class;
      return C;
    }
    return inner;
  }
}
function nested(f = (C = (_Class4 = class C {}, babelHelpers.defineProperty(_Class4, "x", 1), _Class4)) => C, g = () => {
  var _Class5;
  return _Class5 = (0, class {}), babelHelpers.defineProperty(_Class5, "x", 2), _Class5;
}) {
  return [f, g];
}
