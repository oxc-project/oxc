// @pureTaggedTemplates:["ui.*","ui.*.div"] @compilationMode:"infer"
function div(strings, value) {
  return this.prefix + value;
}
const ui = {prefix: 'ui:', div, box: {prefix: 'box:', div}};

function format(value) {
  return value + 1;
}

export function Component({kind, value}) {
  const direct = (ui as any).div`${format(value)}`;
  const nested = (ui[kind] as any).div`${format(value)}`;
  return <div>{direct}{nested}</div>;
}

const first = {kind: 'box', value: 1};
export const FIXTURE_ENTRYPOINT = {
  fn: Component,
  params: [first],
  sequentialRenders: [first, first, {kind: 'box', value: 2}],
};
