# Exit code
1

# stdout
```
  x mask-plugin(create-ts-jsx): create matched TSAsExpression
   ,-[files/match.tsx:1:13]
 1 | const val = 1 as number;
   :             ^^^^^^^^^^^
 2 | debugger;
   `----

  x mask-plugin(create-once-debugger): createOnce matched DebuggerStatement
   ,-[files/match.tsx:2:1]
 1 | const val = 1 as number;
 2 | debugger;
   : ^^^^^^^^^
 3 | export const view = <div data-val={val} />;
   `----

  x mask-plugin(create-ts-jsx): create matched JSXOpeningElement
   ,-[files/match.tsx:3:21]
 2 | debugger;
 3 | export const view = <div data-val={val} />;
   :                     ^^^^^^^^^^^^^^^^^^^^^^
   `----

Found 0 warnings and 3 errors.
Finished in Xms on 2 files with 2 rules using X threads.
```

# stderr
```
```
