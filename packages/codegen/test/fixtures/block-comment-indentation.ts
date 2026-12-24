/** @example
    if (ok) {
      f();
    }
*/
export declare function f(): void;

function g() {
  /**
* @example
     *   g();
 */
  f();
  /* first
     second
   */
  f();
}
