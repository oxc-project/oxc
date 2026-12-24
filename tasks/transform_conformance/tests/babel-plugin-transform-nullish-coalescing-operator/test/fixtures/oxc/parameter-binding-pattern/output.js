var _key, _next;
const pick = ({ [(_key = key()) !== null && _key !== void 0 ? _key : "d"]: value = "" }) => value;
function outer() {
  var _read, _get;
  function inner({ x = (_read = read()) !== null && _read !== void 0 ? _read : 0 }, y = use((_get = get()) !== null && _get !== void 0 ? _get : 1)) {
    return x + y;
  }
  return inner;
}
function nested(cb = ({ [(_next = next()) !== null && _next !== void 0 ? _next : "k"]: v }) => v, fn = () => {
  var _load;
  return (_load = load()) !== null && _load !== void 0 ? _load : 2;
}) {
  return [cb, fn];
}
