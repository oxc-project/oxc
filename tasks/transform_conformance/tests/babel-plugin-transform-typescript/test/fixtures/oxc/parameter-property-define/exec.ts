class UserEvent extends Event {
  constructor(public type: string) { super(type); }
}
const login = new UserEvent("login");
expect(login.type).toBe("login");
expect(Object.hasOwn(login, "type")).toBe(true);

const key = Symbol();
class Example {
  [key] = this.read();
  #snapshot = this.read();
  constructor(public \u0061 = 1, readonly b = 2) {}
  read() { return this.a + this.b; }
  snapshot() { return this.#snapshot; }
}
expect(new Example()[key]).toBe(3);
expect(new Example(3, 4).snapshot()).toBe(7);
