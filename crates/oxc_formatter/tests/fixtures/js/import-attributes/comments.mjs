import a from "./a.json" with /* same line */ { type: "json" };
import b from "./b.json" with // end of line
{ type: "json" };
import c from "./c.json" with /* before empty braces */ {};
import d from "./d.json" with
// own line
{ type: "json" };
import e from "./e.json" with { /* inside braces */ type: "json" };
export * from "./f.json" with /* same line */ { type: "json" };
export { g } from "./g.json" with /* same line */ { type: "json" };
