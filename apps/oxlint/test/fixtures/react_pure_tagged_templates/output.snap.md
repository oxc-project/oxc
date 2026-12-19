# Exit code
1

# stdout
```
  x react(preserve-manual-memoization): Existing memoization could not be preserved
    ,-[files/index.jsx:23:16]
 22 | export function UnconfiguredTag({ items }) {
 23 |   const data = useMemo(() => createGroup({ items, title: other`heading` }), [items]);
    :                ^^^|^^^ |
    :                   |    `-- Manual memoization callback starts here
    :                   `-- Manual memoization is not preserved here
 24 |   return <div data={data} />;
    `----
  help: React Compiler could not prove that this useMemo/useCallback remains memoized. Fix related React Compiler errors inside the callback first. If manual memoization is not required for
        semantics, remove it; otherwise restructure the callback to avoid values that invalidate memoization
  note: React Compiler skipped optimizing this component or hook. Additional guidance: https://react.dev/reference/eslint-plugin-react-hooks/lints/preserve-manual-memoization

  x react(memo-dependencies): Found missing memoization dependencies
    ,-[files/index.jsx:28:70]
 27 | export function MissingInterpolationDep({ color }) {
 28 |   const data = useMemo(() => createGroup({ box: ui.div`${color}` }), []);
    :                                                          ^^|^^       ^|
    :                                                            |          `-- This dependency list is missing values used by the callback
    :                                                            `-- Missing dependency `color`
 29 |   return <div data={data} />;
    `----
  help: Missing dependencies can cause a value to update less often than it should, resulting in stale UI
  note: React Compiler skipped optimizing this component or hook. Additional guidance: https://react.dev/reference/eslint-plugin-react-hooks/lints/exhaustive-deps

  x react(preserve-manual-memoization): Existing memoization could not be preserved
    ,-[files/index.jsx:36:10]
 35 |   values.push(props);
 36 |   return useCallback(() => [tag`red`, values], [values]);
    :          ^^^^^|^^^^^ |
    :               |      `-- Manual memoization callback starts here
    :               `-- Manual memoization is not preserved here
 37 | }
    `----
  help: React Compiler could not prove that this useMemo/useCallback remains memoized. Fix related React Compiler errors inside the callback first. If manual memoization is not required for
        semantics, remove it; otherwise restructure the callback to avoid values that invalidate memoization
  note: React Compiler skipped optimizing this component or hook. Additional guidance: https://react.dev/reference/eslint-plugin-react-hooks/lints/preserve-manual-memoization

  x react(hooks): Hooks must always be called in a consistent order and may not be called conditionally
    ,-[files/index.jsx:41:5]
 40 |   if (cond) {
 41 |     ui.useTheme();
    :     ^^^^^|^^^^^
    :          `-- This Hook is called conditionally
 42 |   }
    `----
  help: Call Hooks unconditionally at the top level of the component or custom Hook
  note: React Compiler skipped optimizing this component or hook. Additional guidance: https://react.dev/reference/eslint-plugin-react-hooks/lints/rules-of-hooks

Found 0 warnings and 4 errors.
Finished in Xms on 1 file with 3 rules using X threads.
```

# stderr
```
```
