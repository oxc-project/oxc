// A JSX arrow body keeps the walk out (`right_edge_leaf_end`); its parens are a group-fit pair
// (DIVERGENCES.md#paren-comment-fixpoint): when multiline, the parens are re-printed and the comment stays inside them
multiline = (a) => (<div>
  <span>very long content here to force multiline breaking of the jsx element</span>
</div> /* stays */);
// ... when flat, the parens are dropped and the comment moves behind the `;`
flat = (a) => (<div /> /* behind the semicolon */);
function returned() {
  return (<div /> /* behind the semicolon */);
}
// A class field's terminator takes the comments too
class Fields {
  render = () => (<X /> /* behind the semicolon */);
}
// A `for` head has no terminator of its own: the comment trails the element
for (const a = (<div /> /* trails */); ;) {}
for (let render = () => (<X /> /* trails */); ; ) {}
// A declarator's initializer and an assignment's right-hand side too
const element = (<div className="aaaaaaaaaaaaaaaaaaaaaaaaa" id="bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb" /> /* stays */);
const short = (<div /> /* behind the semicolon */);
assigned = (<div className="aaaaaaaaaaaaaaaaaaaaaaaaa" id="bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb" /> /* stays */);
const both = (<div /> /* a */) /* b */;
