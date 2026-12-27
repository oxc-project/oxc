let Example = class Example {
  constructor(first, ...rest) {}
  run(...args) {
    return class {
      method() {}
    };
  }
};
babelHelpers.decorate([
  babelHelpers.decorateParam(0, dec),
  babelHelpers.decorateMetadata("design:type", Function),
  babelHelpers.decorateMetadata("design:paramtypes", [Array]),
  babelHelpers.decorateMetadata("design:returntype", void 0)
], Example.prototype, "run", null);
Example = babelHelpers.decorate([babelHelpers.decorateParam(1, dec), babelHelpers.decorateMetadata("design:paramtypes", [String, Array])], Example);
