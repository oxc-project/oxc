class Child extends Parent {
  method() {
    var _superprop_getKey = () => super.key;
    return babelHelpers.asyncToGenerator(function* () {
      class Nested extends Other {
        static field = super.value++;
        static [_superprop_getKey()] = super.value;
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
    })();
  }
}
