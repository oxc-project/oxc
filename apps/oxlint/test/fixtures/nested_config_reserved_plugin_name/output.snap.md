# Exit code
1

# stdout
```
Failed to build configuration from <fixture>/files/reserved/.oxlintrc.json.

  x Plugin name 'node' is reserved, and cannot be used for JS plugins.
  | 
  | The 'node' plugin is already implemented natively in Rust within oxlint.
  | Using both the native and JS versions would create ambiguity about which rules to use.
  | 
  | To use an external 'node' plugin instead, provide a custom alias:
  | 
  | "jsPlugins": [{ "name": "node-js", "specifier": "eslint-plugin-node" }]
  | 
  | Then reference rules using your alias:
  | 
  | "rules": {
  |   "node-js/rule-name": "error"
  | }
  | 
  | See: https://oxc.rs/docs/guide/usage/linter/js-plugins.html
```

# stderr
```
```
