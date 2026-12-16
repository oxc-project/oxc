interface A { [key: any]: string }
interface B { [key: (boolean)]: string }
interface C { [key: ("x")]: string }
interface D { [key: string | boolean]: string }
