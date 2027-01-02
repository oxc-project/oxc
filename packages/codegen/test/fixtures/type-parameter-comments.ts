export declare function f /* keep */ <T>(x: T): T;
interface Box {
  map /* keep */ <T, U>(x: T): U;
}
type Value /* before */ <T> /* after */ = T;
declare function g
  /* on its own line */
  <T>(x: T): T;
