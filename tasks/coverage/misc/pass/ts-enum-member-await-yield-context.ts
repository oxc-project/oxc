async function f() {
  const enum E { await = 1, A = await }
}
function* g() {
  enum E { yield = 1, A = yield, B = A | yield }
  const enum F { yield = 1, A = yield, B = A | yield }
}
