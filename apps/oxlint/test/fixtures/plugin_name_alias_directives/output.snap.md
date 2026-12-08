# Exit code
1

# stdout
```
  x vuejs(no-ref-as-operand): Must use `.value` to read or write the value wrapped by `ref()`.
    ,-[files/Component.vue:22:12]
 21 | // Not disabled
 22 | const ok = count + 1;
    :            ^^^^^
 23 | 
    `----

  ! Unused eslint-disable directive (no problems were reported).
    ,-[files/Component.vue:25:1]
 24 | // Unused directive with the plugin's own name
 25 | // eslint-disable-next-line vue/no-ref-as-operand
    : ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
 26 | const safe = count.value + 1;
    `----

  x foojs(no-var): Use `let` or `const`
    ,-[files/index.js:10:1]
  9 | // Not disabled
 10 | var c = 3;
    : ^^^^^^^^^^
 11 | 
    `----

  ! Unused eslint-disable directive (no problems were reported).
    ,-[files/index.js:17:1]
 16 | // Unused, because the next line has no `var`
 17 | // eslint-disable-next-line foo/no-var
    : ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
 18 | let d = 4;
    `----

  ! Unused eslint-disable directive (no problems were reported).
    ,-[files/index.js:21:1]
 20 | // Unused, because the `bar` plugin has no `no-var` rule
 21 | // eslint-disable-next-line bar/no-var
    : ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
 22 | var e = 5;
    `----

  x foojs(no-var): Use `let` or `const`
    ,-[files/index.js:22:1]
 21 | // eslint-disable-next-line bar/no-var
 22 | var e = 5;
    : ^^^^^^^^^^
 23 | 
    `----

  x foojs(no-var): Use `let` or `const`
    ,-[files/index.js:27:1]
 26 | /* eslint-enable foo/no-var */
 27 | var g = 7;
    : ^^^^^^^^^^
    `----

Found 3 warnings and 4 errors.
Finished in Xms on 2 files with 3 rules using X threads.
```

# stderr
```
```
