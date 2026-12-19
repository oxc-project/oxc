type Infer<T> = T extends // Infer from
  // the function parameter
  (value: infer U) => void ? U : never;

type Both<T> = T /* check */ extends /* constraint */ U ? T : never;

type Own<T> = T extends
  /* constraint */
  U ? T : never;
