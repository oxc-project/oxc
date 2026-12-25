test.each`
  a | b
  ${() => { n = o }} | ${2}
  ${`multi
line`} | ${<a>
  <b />
</a>}
`("$a", () => {});
