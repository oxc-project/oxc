class Child extends Parent {
  async method() {
    class Nested extends Other {
      static field = super.value++;
      static [super.key] = super.value;
      static {
        super.value += 1;
      }
    }
    return {
      get value() {
        return super.value++;
      },
      set value(value) {
        [super.value] = [value];
      },
    };
  }
}
