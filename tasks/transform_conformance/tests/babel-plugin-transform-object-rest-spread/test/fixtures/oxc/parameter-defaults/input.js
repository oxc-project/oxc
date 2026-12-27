function f({ a, ...x }, b = a) {
  return b;
}

function g({ a, ...x }, b = ({ a }, b = a) => b) {
  return b;
}

const read = ({ key, ...rest }, { [key]: value } = rest) => value;
