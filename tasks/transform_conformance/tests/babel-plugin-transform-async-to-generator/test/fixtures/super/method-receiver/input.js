class Child extends Parent {
  async method() {
    super.tag`text ${1}`;
    super[key]`text`;
    (super.call)(1);
    super.object.tag`text`;
  }
}
