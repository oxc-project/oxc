@function() { let y = x[0]; } class A {}

class B {
  @class { static { let y = x[0]; } } m() {}
}
