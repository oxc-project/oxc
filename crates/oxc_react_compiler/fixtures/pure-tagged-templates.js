// @pureTaggedTemplates:["append","tag","String.raw","styled.*","styled.div.css","styled.*.label"] @compilationMode:"infer"
import {useMemo} from 'react';

function append(values, value) {
  values.push(value);
}
const tag = String.raw;
const styled = {
  configure: append,
  list: strings => [strings[0]],
  div: Object.assign(strings => strings[0], {css: tag}),
  span: {label: tag},
};

export function Component({items, color}) {
  // A pure tag can return a fresh array that subsequent writes and calls mutate.
  const values = styled.list`values`;
  values[0] += ':';
  append(values, color);
  styled.configure(values, items);
  const heading = tag`heading`;
  const data = useMemo(
    () => [
      heading,
      String.raw`path`,
      styled.div`box`,
      styled.div.css`color: ${color}`,
      styled.span.label`items: ${items}`,
    ],
    [heading, items, color]
  );
  return <div>{values}{data}</div>;
}

const first = {items: 1, color: 'red'};
export const FIXTURE_ENTRYPOINT = {
  fn: Component,
  params: [first],
  sequentialRenders: [first, first, {items: 1, color: 'blue'}, {items: 2, color: 'blue'}, first],
};
