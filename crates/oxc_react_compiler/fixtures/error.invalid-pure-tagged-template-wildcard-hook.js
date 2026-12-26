// @pureTaggedTemplates:["styled.*"] @compilationMode:"infer"
export function Component({ cond }) {
  if (cond) {
    styled.useTheme();
  }
  return <div />;
}
