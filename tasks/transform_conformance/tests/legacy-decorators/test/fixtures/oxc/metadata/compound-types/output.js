import { dec } from "./lib";
class Example {
  same;
  mixed;
  intersection;
  conditional;
  promise;
}
babelHelpers.decorate([dec, babelHelpers.decorateMetadata("design:type", String)], Example.prototype, "same", void 0);
babelHelpers.decorate([dec, babelHelpers.decorateMetadata("design:type", Object)], Example.prototype, "mixed", void 0);
babelHelpers.decorate([dec, babelHelpers.decorateMetadata("design:type", void 0)], Example.prototype, "intersection", void 0);
babelHelpers.decorate([dec, babelHelpers.decorateMetadata("design:type", Boolean)], Example.prototype, "conditional", void 0);
babelHelpers.decorate([dec, babelHelpers.decorateMetadata("design:type", typeof Promise === "undefined" ? Object : Promise)], Example.prototype, "promise", void 0);
class Service {}
class Consumer {
  service;
}
babelHelpers.decorate([dec, babelHelpers.decorateMetadata("design:type", typeof Service === "undefined" ? Object : Service)], Consumer.prototype, "service", void 0);
