import.source('./foo.wasm');
import.defer('./foo.js');
import.sync('./foo.js');
import.sync('./foo.json', { with: { type: 'json' } });
const veryLongVariableNameForTesting = import.sync('./some/very/long/path/to/a/module.json', { with: { type: 'json' } });
