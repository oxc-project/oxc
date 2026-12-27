const calls: number[] = [];
function observe(_method: unknown, context: ClassMethodDecoratorContext) {
  context.addInitializer(function (this: any) {
    let value: unknown;
    Object.defineProperty(this, "id", {
      get: () => value,
      set(next) { value = next; calls.push(next); }
    });
  });
}
class Service {
  constructor(public id: number) {}
  @observe refresh() {}
  copy = this.id;
}
const service = new Service(42);
expect(calls).toEqual([42]);
expect(service.id).toBe(42);
expect(service.copy).toBe(42);
