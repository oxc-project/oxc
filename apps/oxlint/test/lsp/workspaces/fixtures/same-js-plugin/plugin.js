const plugin = {
  meta: {
    name: 'js-plugin',
  },
  rules: {
    'test-rule': {
      create(context) {
        return {
          DebuggerStatement(debuggerStatement) {
            context.report({
              message: 'Found a debugger statement',
              node: debuggerStatement,
            });
          },
        };
      },
    },
  },
};


export default plugin;
