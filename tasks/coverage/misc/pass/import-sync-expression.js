// https://github.com/tc39/proposal-import-sync
const x = import.sync("baz");
import.sync("./foo.js");
import.sync("./foo.json", { with: { type: "json" } });
import.sync("./foo.json",);
import.sync("./foo.json", { with: { type: "json" } },);
const { a } = import.sync("./foo.js");
import.sync("./foo.js").default();
// `sync` is only special after `import.`
const sync = 1;
obj.sync(sync);
