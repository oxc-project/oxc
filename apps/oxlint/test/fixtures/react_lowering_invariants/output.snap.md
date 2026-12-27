# Exit code
1

# stdout
```
  x react(invariant): (BuildHIR::lowerAssignment) Could not find binding for declaration.
   ,-[files/jsx-param-default.tsx:4:14]
 3 |     foo();
 4 |   } catch ({ a }) {
   :              ^
 5 |     bar(a);
   `----
  help: Please report this internal React Compiler error to Oxc with a minimal reproduction
  note: This is an internal React Compiler error; the component or hook was not optimized. Additional guidance: https://github.com/oxc-project/oxc/issues/new/choose

  x react(invariant): (BuildHIR::lowerAssignment) Could not find binding for declaration.
   ,-[files/using-nested-catch.tsx:6:16]
 5 |       foo();
 6 |     } catch ({ a }) {
   :                ^
 7 |       bar(a);
   `----
  help: Please report this internal React Compiler error to Oxc with a minimal reproduction
  note: This is an internal React Compiler error; the component or hook was not optimized. Additional guidance: https://github.com/oxc-project/oxc/issues/new/choose

Found 0 warnings and 2 errors.
Finished in Xms on 2 files with 1 rules using X threads.
```

# stderr
```
```
