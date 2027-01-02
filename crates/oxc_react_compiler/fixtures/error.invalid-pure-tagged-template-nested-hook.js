// @pureTaggedTemplates:["styled.*.css"] @compilationMode:"infer"
export function Component() {
  return <button onClick={() => styled.useTheme()} />;
}
