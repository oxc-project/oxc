n({ a: 1 }, ([c] = l));
n(({c} = l), c = l);
function* g() {
  n({ a: 1 }, (yield [c] = l));
  n(c = l, yield c = l);
}
new N([1], ...({c} = l));
