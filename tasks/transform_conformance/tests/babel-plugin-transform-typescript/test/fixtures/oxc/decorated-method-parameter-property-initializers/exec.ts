const updates: unknown[] = [];

function observeId(_method: unknown, context: ClassMethodDecoratorContext) {
  context.addInitializer(function (this: any) {
    let value: unknown;
    Object.defineProperty(this, "id", {
      get: () => value,
      set(next) {
        value = next;
        updates.push(next);
      },
    });
  });
}

class Service {
  constructor(public id: number) {}
  @observeId refresh() {}
}
const service = new Service(42);
expect(updates).toEqual([42]);
expect(service.id).toBe(42);
