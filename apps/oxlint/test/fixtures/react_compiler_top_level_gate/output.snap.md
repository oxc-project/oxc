# Exit code
1

# stdout
```
  x react(globals): Cannot reassign variables declared outside of the component/hook
   ,-[files/arrow-hook.js:8:3]
 7 |   const [step] = useState(1);
 8 |   count = count + step;
   :   ^^|^^
   :     `-- `count` cannot be reassigned
 9 |   return count;
   `----
  help: Variable `count` is declared outside of the component/hook. Reassigning this value during render is a side effect which can cause unpredictable behavior. If this variable is used in
        rendering, use useState instead. Otherwise, update it in an effect
  note: React Compiler skipped optimizing this component or hook. Additional guidance: https://react.dev/reference/eslint-plugin-react-hooks/lints/globals

  x react(globals): Cannot reassign variables declared outside of the component/hook
   ,-[files/memo-only.jsx:5:3]
 4 | export const Component = React.memo(function (props) {
 5 |   someGlobal = true;
   :   ^^^^^|^^^^
   :        `-- `someGlobal` cannot be reassigned
 6 |   return <div>{props.text}</div>;
   `----
  help: Variable `someGlobal` is declared outside of the component/hook. Reassigning this value during render is a side effect which can cause unpredictable behavior. If this variable is used in
        rendering, use useState instead. Otherwise, update it in an effect
  note: React Compiler skipped optimizing this component or hook. Additional guidance: https://react.dev/reference/eslint-plugin-react-hooks/lints/globals

  x react(globals): Cannot reassign variables declared outside of the component/hook
   ,-[files/module-level-probe.test.tsx:7:3]
 6 | export function Probe() {
 7 |   result = useState(1)[0];
   :   ^^^|^^
   :      `-- `result` cannot be reassigned
 8 |   return null;
   `----
  help: Variable `result` is declared outside of the component/hook. Reassigning this value during render is a side effect which can cause unpredictable behavior. If this variable is used in
        rendering, use useState instead. Otherwise, update it in an effect
  note: React Compiler skipped optimizing this component or hook. Additional guidance: https://react.dev/reference/eslint-plugin-react-hooks/lints/globals

  x react(globals): Cannot reassign variables declared outside of the component/hook
   ,-[files/wrapped-default.jsx:7:5]
 6 |   forwardRef(function Wrapped(props, ref) {
 7 |     someGlobal = true;
   :     ^^^^^|^^^^
   :          `-- `someGlobal` cannot be reassigned
 8 |     return <div ref={ref}>{props.text}</div>;
   `----
  help: Variable `someGlobal` is declared outside of the component/hook. Reassigning this value during render is a side effect which can cause unpredictable behavior. If this variable is used in
        rendering, use useState instead. Otherwise, update it in an effect
  note: React Compiler skipped optimizing this component or hook. Additional guidance: https://react.dev/reference/eslint-plugin-react-hooks/lints/globals

Found 0 warnings and 4 errors.
Finished in Xms on 6 files with 2 rules using X threads.
```

# stderr
```
```
