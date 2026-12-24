// DIVERGENCES.md#opener-own-line-comment
// A line or an own-line comment at the end of a computed key, or inside it, makes it a block
x = {
  [a // c
  ]: 1,
  [a
  // c
  ]: 1,
  [a // c
  ]() {},
  [a /* c */]: 1,
  [a /* c */] /* d */: 1,
  [(
    /* key */
    a + b
  ) * c]: 1,
};
class A {
  [a // c
  ] = 1;
}

// Behind the `]`
class B {
  [a] /* c */ = 1;
  [a] /* c */;
  static [a]; // prettier-ignore
  static [a // prettier-ignore
  ];
}
