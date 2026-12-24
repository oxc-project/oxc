export type A<T> = T extends infer /* keep */ U ? U : never;
export type B<T> = T extends infer // keep
  U extends string ? U : never;
export type C<T> = T extends infer
  /** keep */
  U ? U : never;
