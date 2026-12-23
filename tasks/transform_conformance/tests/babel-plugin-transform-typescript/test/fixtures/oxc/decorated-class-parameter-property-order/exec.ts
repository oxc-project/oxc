function trace(_value: unknown, _context: ClassDecoratorContext) {}

@trace
class User {
  greeting = this.greet();
  constructor(public name: string) {}
  greet() {
    return `hi ${this.name}`;
  }
}
expect(new User("bob").greeting).toBe("hi undefined");
