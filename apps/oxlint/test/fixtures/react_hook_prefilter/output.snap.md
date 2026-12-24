# Exit code
1

# stdout
```
  x react(hooks): Hooks must always be called in a consistent order and may not be called conditionally
   ,-[files/asi-decimal.ts:5:5]
 4 |     const x = 1.
 5 |     React.useState(0);
   :     ^^^^^^^|^^^^^^
   :            `-- This Hook is called conditionally
 6 |     return x;
   `----
  help: Call Hooks unconditionally at the top level of the component or custom Hook
  note: React Compiler skipped optimizing this component or hook. Additional guidance: https://react.dev/reference/eslint-plugin-react-hooks/lints/rules-of-hooks

  x react(hooks): Hooks must always be called in a consistent order and may not be called conditionally
   ,-[files/comment-function.ts:4:5]
 3 |     // Call the hook function
 4 |     useState(0);
   :     ^^^^|^^^
   :         `-- This Hook is called conditionally
 5 |   }
   `----
  help: Call Hooks unconditionally at the top level of the component or custom Hook
  note: React Compiler skipped optimizing this component or hook. Additional guidance: https://react.dev/reference/eslint-plugin-react-hooks/lints/rules-of-hooks

  x react(hooks): Hooks must always be called in a consistent order and may not be called conditionally
   ,-[files/comment-namespace.ts:3:5]
 2 |       if (cond) {
 3 | ,->     React // ns
 4 | |->       .useState(0);
   : `---- This Hook is called conditionally
 5 |       }
   `----
  help: Call Hooks unconditionally at the top level of the component or custom Hook
  note: React Compiler skipped optimizing this component or hook. Additional guidance: https://react.dev/reference/eslint-plugin-react-hooks/lints/rules-of-hooks

  x react(hooks): Hooks must always be called in a consistent order and may not be called conditionally
   ,-[files/comment-period.ts:4:5]
 3 |     // Initialize state.
 4 |     React.useState(0);
   :     ^^^^^^^|^^^^^^
   :            `-- This Hook is called conditionally
 5 |   }
   `----
  help: Call Hooks unconditionally at the top level of the component or custom Hook
  note: React Compiler skipped optimizing this component or hook. Additional guidance: https://react.dev/reference/eslint-plugin-react-hooks/lints/rules-of-hooks

  x react(globals): Cannot reassign variables declared outside of the component/hook
   ,-[files/directive-opt-in.ts:5:3]
 4 |   "use memo";
 5 |   count = count + 1;
   :   ^^|^^
   :     `-- `count` cannot be reassigned
 6 |   return count;
   `----
  help: Variable `count` is declared outside of the component/hook. Reassigning this value during render is a side effect which can cause unpredictable behavior. If this variable is used in
        rendering, use useState instead. Otherwise, update it in an effect
  note: React Compiler skipped optimizing this component or hook. Additional guidance: https://react.dev/reference/eslint-plugin-react-hooks/lints/globals

  x react(hooks): Hooks must always be called in a consistent order and may not be called conditionally
   ,-[files/nbsp-before-hook.ts:4:6]
 3 |   if (cond) {
 4 |      useState(0);
   :      ^^^^|^^^
   :          `-- This Hook is called conditionally
 5 |   }
   `----
  help: Call Hooks unconditionally at the top level of the component or custom Hook
  note: React Compiler skipped optimizing this component or hook. Additional guidance: https://react.dev/reference/eslint-plugin-react-hooks/lints/rules-of-hooks

Found 0 warnings and 6 errors.
Finished in Xms on 7 files with 2 rules using X threads.
```

# stderr
```
```
