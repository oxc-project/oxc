const pick = ({ [key() ?? "d"]: value = "" }) => value;

function outer() {
  function inner({ x = read() ?? 0 }, y = use(get() ?? 1)) {
    return x + y;
  }
  return inner;
}

function nested(cb = ({ [next() ?? "k"]: v }) => v, fn = () => load() ?? 2) {
  return [cb, fn];
}
