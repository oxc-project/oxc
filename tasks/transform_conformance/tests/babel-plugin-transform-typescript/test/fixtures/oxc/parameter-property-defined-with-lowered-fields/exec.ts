class Base {}
Object.defineProperty(Base.prototype, "type", {
  get() {
    return "base";
  },
});

class UserEvent extends Base {
  constructor(public type: string) {
    super();
  }
}

const event = new UserEvent("login");
expect(Object.getOwnPropertyDescriptor(event, "type")?.value).toBe("login");
