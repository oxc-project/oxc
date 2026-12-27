async () => {
  x = await (a /* c */);
  await (a // c
  );
  x = b || await (a /* c */);
  x = (await (a /* c */)).b;
  x = await (a, b /* c */);
  x = await /* c */ a;
  x = [await (a // c
  ), b];
};
