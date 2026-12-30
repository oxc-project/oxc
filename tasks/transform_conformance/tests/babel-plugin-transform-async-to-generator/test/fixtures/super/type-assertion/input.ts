class Child extends Parent {
  async method() {
    super.value! = 1;
    (super.value as number) += 1;
    (<number>super.value)++;
    super.call!(1);
    (super.tag as Tag)`text`;
  }
}
