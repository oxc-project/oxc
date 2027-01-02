class Derived extends Base {
  static {
    super.tag`top`;
    if (enabled) super.tag`nested`;
  }

  static run = () => super.tag`arrow`;

  #method() {
    return () => super.tag`private`;
  }
}
