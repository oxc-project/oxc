import { dec } from "./lib";

class Example<T, U> {
  @dec same!: "a" | "b";
  @dec mixed!: string | number;
  @dec intersection!: string & never;
  @dec conditional!: T extends U ? boolean : false;
  @dec promise!: Promise<string>;
}

interface Service {}
class Service {}

class Consumer {
  @dec service!: Service;
}
