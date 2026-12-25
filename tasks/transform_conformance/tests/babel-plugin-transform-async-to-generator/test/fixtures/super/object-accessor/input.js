const outer = {
  get a() {
    return async () => super.a;
  },
  set b(value) {
    (async () => {
      super.b = value;
    })();
  },
  async c() {
    const inner = {
      get d() {
        return async () => super.d();
      },
    };
    return super.c(inner);
  },
};
