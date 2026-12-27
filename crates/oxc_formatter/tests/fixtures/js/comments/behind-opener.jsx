// A comment ending its line behind an opener keeps a line of its own, as in an array
a = {
  [
    /* key */
    b
  ]: 1,
  [
    // prettier-ignore
    b   +   c
  ]: 1,
  [(
    /* @__PURE__ */
    f(), g()
  )]: 1,
  [(
    /* key */
    a + b
  ) * c]: 1,
  [
    /* key 1 */
    /* key 2 */
    b
  ]: 1,
  [
    /* key */
    b /* behind the key */
  ] /* behind the bracket */: 1,
};

class A {
  [
    /* key */
    b
  ] = 1;
  [
    /* key */
    m
  ]() {}
}

for (
  /* left */
  a in b
) {
}
for (
  /* left */
  const a of b
) {
}

x = <
  /* name */
  a b="1" />;
x = <a b=
  /* value */
  "1" />;
