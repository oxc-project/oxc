import type { Plugin } from "#oxlint/plugins";

const plugin: Plugin = {
  meta: {
    name: "bad-plugin",
  },
  rules: {
    valid: {
      create() {
        return {};
      },
    },
    // Invalid `meta.fixable` - loading the plugin fails part-way through registering its
    // rules, after the `valid` rule has already been registered.
    invalid: {
      meta: {
        fixable: "oops",
      },
      create() {
        return {};
      },
    },
  },
};

export default plugin;
