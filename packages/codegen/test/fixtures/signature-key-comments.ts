interface I {
  readonly /* keep */ "foo" /* keep2 */ ?: string;
  get /* getter */ "bar"(): string;
}

type T = {
  readonly /* before */ 0xFF /* after */ ?: boolean;
  "baz" /* method */ ?(): void;
};
