// A derived class with fields but no constructor gets a synthesized constructor
// that passes its own arguments through to the parent class, matching `tsc`
// output for `useDefineForClassFields: false`.
class Base {
  constructor(public s: number) {}
}

class Child extends Base {
  x = 1;
}
