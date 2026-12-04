// Only comments inside compiled functions may be pruned; comments anchored
// elsewhere — including expression comments in untouched statements, such as
// bundler magic comments — must survive the transform (see prune_inner_comments).
import { useState } from 'react';

const Lazy = import(/* webpackChunkName: "authScreens.prefetch" */ './AuthScreens');

/** doc comment */
export function Component(props) {
  // inner comment: pruned with the replaced function body
  const [count, setCount] = useState(0);
  return <div onClick={() => setCount(count + 1)}>{props.text}: {count}</div>;
}

export const FIXTURE_ENTRYPOINT = {
  fn: Component,
  params: [{ text: 'hello' }],
};
