var _refresh_dec;
let _init;
function observeId(_method, context) {
  context.addInitializer(function() {
    let value;
    Object.defineProperty(this, "id", {
      get: () => value,
      set(next) {
        value = next;
        console.log("updated", next);
      }
    });
  });
}
_refresh_dec = [[void 0, observeId]];
class Service {
  constructor(id) {
    babelHelpers.runInitializers(_init, 5, this);
    this.id = id;
  }
  refresh() {}
}
_init = babelHelpers.decoratorStart(null);
babelHelpers.decorateElement(_init, 1, "refresh", _refresh_dec, Service);
babelHelpers.decoratorMetadata(_init, Service);
console.log(new Service(42).id);
