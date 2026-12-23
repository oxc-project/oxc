function observeId(_method: unknown, context: ClassMethodDecoratorContext) {
  context.addInitializer(function (this: any) {
    let value: unknown;
    Object.defineProperty(this, "id", {
      get: () => value,
      set(next) {
        value = next;
        console.log("updated", next);
      },
    });
  });
}

class Service {
  constructor(public id: number) {}
  @observeId refresh() {}
}
console.log(new Service(42).id);
