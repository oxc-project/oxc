type Accessors = {
  get item<U extends string>(): U;
  set item<T = string>(value: T);
};
