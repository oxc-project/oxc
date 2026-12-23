class UserEvent extends Event {
  constructor(type) {
    super(type);
    babelHelpers.defineProperty(this, "type", type);
  }
}
console.log(new UserEvent("login").type);
