const log: unknown[] = [];
function observe(_method: unknown, context: ClassMethodDecoratorContext) {
  context.addInitializer(function (this: any) { log.push(this.read()); });
}
class Base {}
class Item extends Base {
  nested = new (class {
    constructor(public value = 1) {}
  })();
  snapshot = this.read();
  constructor(public id: number) {
    super();
    log.push(this.id);
  }
  @observe read() { return this.#read(); }
  #read() { return this.id; }
}

const item = new Item(42);
expect(log).toEqual([undefined, 42]);
expect(item.snapshot).toBe(42);
expect(item.nested.value).toBe(1);
