// The `(` is of the `require` or the `import`: no cast
import a = require /** @type {T} */ ("b");
let c: import /** @type {T} */ ("b").C;
