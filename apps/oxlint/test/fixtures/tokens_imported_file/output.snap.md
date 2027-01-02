# Exit code
1

# stdout
```
  x tokens-plugin(tokens): Line " Imported by `index.js`"
  | Keyword "export"
  | Keyword "const"
  | Identifier "b"
  | Punctuator "="
  | Block " inline "
  | Numeric "2"
  | Punctuator ";"
   ,-[files/imported.js:1:1]
 1 | ,-> // Imported by `index.js`
 2 | `-> export const b = /* inline */ 2;
   `----

  x tokens-plugin(tokens): Line " Imports a linted file and an unlinted file"
  | Keyword "import"
  | Punctuator "{"
  | Identifier "b"
  | Punctuator "}"
  | Identifier "from"
  | String "\"./imported.js\""
  | Punctuator ";"
  | Keyword "import"
  | Punctuator "{"
  | Identifier "missing"
  | Punctuator "}"
  | Identifier "from"
  | String "\"../dependency.js\""
  | Punctuator ";"
   ,-[files/index.js:1:1]
 1 | ,-> // Imports a linted file and an unlinted file
 2 | |   import { b } from "./imported.js";
 3 | `-> import { missing } from "../dependency.js";
   `----

  x import(named): named import "missing" not found
   ,-[files/index.js:3:10]
 2 | import { b } from "./imported.js";
 3 | import { missing } from "../dependency.js";
   :          ^^^^^^^
   `----
  help: Does "../dependency.js" have the export "missing"?

Found 0 warnings and 3 errors.
Finished in Xms on 2 files with 2 rules using X threads.
```

# stderr
```
```
