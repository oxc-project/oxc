// @outputMode:"lint"
// Unlike the TS implementation, the operands of a coercing binary operator such as `>`
// are not inferred to be primitives (see `fixtures/sprout/arithmetic-coercion-mutable-branch.js`).
// `older` therefore stays a possibly-mutable value derived from the `totals()` result, so
// `describe(older)` may mutate the object that `total` was read from and the `useMemo`
// cannot be preserved. eslint-plugin-react-hooks infers `older` to be a primitive from
// `older > 0` and reports nothing here (oxc-project/oxc#29985).
import {useMemo} from 'react';
import {describe, totals} from './helpers';

export function Band() {
  const {older, total} = totals();
  const counts = useMemo(() => ({sessions: total}), [total]);
  return (
    <p>
      {older > 0 && describe(older)}
      {counts.sessions}
    </p>
  );
}
