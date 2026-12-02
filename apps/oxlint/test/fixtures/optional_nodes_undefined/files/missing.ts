// Missing optional nodes must be `undefined` in the AST given to JS plugins,
// matching `@typescript-eslint/parser` (https://github.com/oxc-project/oxc/issues/30678).
// Core ESTree optional fields (e.g. `ForStatement.init`) must stay `null`,
// also matching TS-ESTree. Control cases with the nodes present are in `present.ts`.

foo();
new Bar();
tag`x`;

function fn() {}

const arrow = () => {};

("string literal statement");

class Klass {}

enum Enum {
  Member,
}

type Alias = string;

type Param<T> = T;

interface Interface {
  method(): void;
  [k: string]: any;
}

function rest(...args) {}

let typedIdentifier;

const { x, ...restPattern } = obj;

for (;;) {}
try {
} catch {}
const fnExpr = function () {};
