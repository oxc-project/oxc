test.each`
  a | b
  ${1} | ${`x
y`}
  ${`multi

line`} | ${2}
`("$a", () => {});
