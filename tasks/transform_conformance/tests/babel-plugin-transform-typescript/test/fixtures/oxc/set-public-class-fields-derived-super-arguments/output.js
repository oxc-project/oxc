class Base {
  constructor(s) {
    this.s = s;
  }
}
class Child extends Base {
  constructor() {
    super(...arguments);
    this.x = 1;
  }
}
