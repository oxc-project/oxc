# Exit code
1

# stdout
```
  x fix-unused-disable-directives-plugin(no-debugger): Remove debugger statement
   ,-[files/index.js:5:1]
 4 | const b = 2;
 5 | debugger;
   : ^^^^^^^^^
   `----

  x fix-unused-disable-directives-plugin(no-debugger): Remove debugger statement
   ,-[files/index.vue:6:1]
 5 | const b = 2;
 6 | debugger;
   : ^^^^^^^^^
 7 | </script>
   `----

Found 0 warnings and 2 errors.
Finished in Xms on 2 files with 1 rules using X threads.
```

# stderr
```
```

# File altered: files/index.js
```
const a = 1;
const b = 2;
debugger;

```

# File altered: files/index.vue
```
<script setup>
const a = 1;
const b = 2;
debugger;
</script>

```
