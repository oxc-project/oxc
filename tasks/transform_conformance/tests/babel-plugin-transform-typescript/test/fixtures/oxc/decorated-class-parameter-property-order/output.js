var _User_decorators;
let _init;
function trace(_value, _context) {}
_User_decorators = [[void 0, trace]];
class User {
  constructor(name) {
    babelHelpers.defineProperty(this, "name", void 0);
    babelHelpers.defineProperty(this, "greeting", this.greet());
    this.name = name;
  }
  greet() {
    return `hi ${this.name}`;
  }
}
_init = babelHelpers.decoratorStart(null);
User = babelHelpers.decorateElement(_init, 0, "User", _User_decorators, User);
babelHelpers.runInitializers(_init, 1, User);
console.log(new User("bob").greeting);
