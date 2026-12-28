const classes = [];
for (let i = 0; i < 3; i++) {
  if (i !== 1)
    classes.push(class {
      #read() { return i; }
      read() { return this.#read(); }
    });
  else
    classes.push(class Named {
      static #value() { return i; }
      read() { return Named.#value(); }
    });
}
expect(classes.map(C => new C().read())).toEqual([0, 1, 2]);

let Getter;
label: Getter = class {
  get #value() { return 42; }
  get value() { return this.#value; }
};
expect(new Getter().value).toBe(42);
