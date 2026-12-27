function make(_method) {
  for (let i = 0; i < 2; i++) {
    use(class {
      #method() { return _method(i); }
      get #value() { return i; }
      set #value(v) { i = v; }
      async #load() {}
      *#items() {}
      read() { return this.#method(); }
    });
  }
}

function strict() {
  "use strict";
  {
    class C { #method() {} }
  }
}
