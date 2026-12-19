// @pureTaggedTemplates:["css"] @compilationMode:"infer"
import {useMemo} from 'react';

// The tag captured by this callback is a parameter, not the configured global.
export function Component({css, items}) {
  const data = useMemo(() => createGroup({items, title: css`heading`}), [css, items]);
  return <div data={data} />;
}
