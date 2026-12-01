class A { accessor get
 m() {} }
class B { accessor set
 m(v) {} }
class C { static accessor get
 [m]() {} }
class D { accessor set
 #m() {} }
class E { accessor get
 "m"() {} }
abstract class F { abstract accessor get
 abstract m<T>(value: T): T }
class G { accessor set
 [index: number]: string }
