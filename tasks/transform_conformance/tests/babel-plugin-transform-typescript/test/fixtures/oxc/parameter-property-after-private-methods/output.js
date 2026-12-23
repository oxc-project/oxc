class Model {
  changed() {}
}
Object.defineProperty(Model.prototype, "id", { set() {
  this.changed();
} });
var _User_brand = /* @__PURE__ */ new WeakSet();
class User extends Model {
  constructor(id) {
    super();
    babelHelpers.classPrivateMethodInitSpec(this, _User_brand);
    this.id = id;
  }
  changed() {
    babelHelpers.assertClassBrand(_User_brand, this, _save).call(this);
  }
}
function _save() {
  console.log("saved");
}
new User(1);
