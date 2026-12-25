// Behind the next modifier, a comment ending its line would split the member in two
class A {
  static
  // c
  async a() {}
  static // c
  async b() {}
  static /* c */ async c() {}
  static async /* c */ d() {}
  static // c
  readonly e = 1;
  static /* c */ accessor f = 1;
  static /* c */ override g() {}
  static /* c */ [h] = 1;
  public /* c */ static // d
  async i() {}
}
