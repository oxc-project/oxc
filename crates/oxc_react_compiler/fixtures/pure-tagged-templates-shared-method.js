// @pureTaggedTemplates:["ui.*.div"] @compilationMode:"infer"
function div() {
  return this.prefix;
}
const ui = {a: {prefix: 'A', div}, b: {prefix: 'B', div}};

export function Component({kind}) {
  const label = ui[kind].div`label`;
  return <div>{label}</div>;
}

export const FIXTURE_ENTRYPOINT = {
  fn: Component,
  params: [{kind: 'a'}],
  sequentialRenders: [{kind: 'a'}, {kind: 'a'}, {kind: 'b'}],
};
