// A block comment at the end of kept parens is inside the block they indent
(aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa as unknown as Bbbbbbbbbbbbbbbbbbbbbbbbbbbbb /* c */).x();
(aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa satisfies Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb /* c */).x;
(await aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb) /* c */).x();
(aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa || bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb /* c */).x();
(aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb /* c */)();
(aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa ? bbbbbbbbbbbbbbbbbbbbbbbbbbb : cccccccccccccccccccccccc /* c */).x();
x = (aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa ? bbbbbbbbbbbbbbbbbbbbbbbbbbb : cccccccccccccccccccccccc /* c */) ? 1 : 2;
async () => {
  await (await source.load(request) /* c */).select(options).finish();
};
