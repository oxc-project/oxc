// @pureTaggedTemplates:["ui.*"] @compilationMode:"infer"
const ui = {
  prefix: 'ui:',
  div() {
    return this.prefix + 'div';
  },
  span() {
    return this.prefix + 'span';
  },
};

export function Component({kind}) {
  const label = ui[kind]`label`;
  return <div>{label}</div>;
}

export const FIXTURE_ENTRYPOINT = {
  fn: Component,
  params: [{kind: 'div'}],
  sequentialRenders: [{kind: 'div'}, {kind: 'div'}, {kind: 'span'}],
};
