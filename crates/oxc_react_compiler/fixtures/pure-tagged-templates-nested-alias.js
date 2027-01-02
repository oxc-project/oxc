// @pureTaggedTemplates:["unwrap"] @compilationMode:"infer"
function unwrap(strings, box) {
  return box.source;
}

export function Component({value}) {
  const source = {};
  const alias = unwrap`${{source}}`;
  alias.value = value;
  return <span>{source.value}</span>;
}

export const FIXTURE_ENTRYPOINT = {
  fn: Component,
  params: [{value: 1}],
  sequentialRenders: [{value: 1}, {value: 1}, {value: 2}, {value: 3}],
};
