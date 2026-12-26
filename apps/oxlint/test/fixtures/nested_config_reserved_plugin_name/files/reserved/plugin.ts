import type { Plugin } from "#oxlint/plugins";

// Plugin's name is reserved - it loads fine on the JS side, but is rejected by Rust
// after loading, leaving the JS-side rule table longer than the Rust-side one.
const plugin: Plugin = {
  meta: {
    name: "node",
  },
  rules: {
    no_debugger: {
      create(context) {
        return {
          DebuggerStatement(node) {
            context.report({ message: "Unexpected debugger statement", node });
          },
        };
      },
    },
  },
};

export default plugin;
