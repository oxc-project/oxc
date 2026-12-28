function fields() {
  return class {
    [key()] = @dec class { static {} };
    accessor [key()] = @dec class { value; };
  };
}

@dec
class Derived extends Base {
  @dec method() {}
}
