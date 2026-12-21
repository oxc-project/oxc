// @enableFlowSuppressions
function Component({value}) {
  // $FlowFixMeé[react-rule-hook]
  return <div>{value * 2}</div>;
}

export const FIXTURE_ENTRYPOINT = {
  fn: Component,
  params: [{value: 1}],
  sequentialRenders: [{value: 1}, {value: 1}, {value: 2}],
};
