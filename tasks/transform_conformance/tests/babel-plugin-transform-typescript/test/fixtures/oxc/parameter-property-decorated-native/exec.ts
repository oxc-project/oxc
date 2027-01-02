function trace(_value: unknown, _context: ClassDecoratorContext) {}
@trace
class User {
  greeting = this.greet();
  constructor(public name: string) {}
  greet() { return "hi " + this.name; }
}
const user = new User("bob");
expect(Object.keys(user)).toEqual(["name", "greeting"]);
expect(user.greeting).toBe("hi undefined");
expect(user.greet()).toBe("hi bob");
