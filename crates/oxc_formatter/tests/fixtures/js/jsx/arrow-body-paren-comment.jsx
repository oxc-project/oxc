// A block comment in a JSX element's parens moves behind the `;`, whether they are re-printed (multiline) or dropped
// (DIVERGENCES.md#paren-comment-fixpoint)
multiline = (a) => (<div>
  <span>very long content here to force multiline breaking of the jsx element</span>
</div> /* behind the semicolon */);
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
const element = (<div className="aaaaaaaaaaaaaaaaaaaaaaaaa" id="bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb" /> /* behind the semicolon */);
const short = (<div /> /* behind the semicolon */);
assigned = (<div className="aaaaaaaaaaaaaaaaaaaaaaaaa" id="bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb" /> /* behind the semicolon */);
const both = (<div /> /* a */) /* b */;
const and = a && (<div /> /* behind the semicolon */);
// A line comment stays inside
const line = (a) => (<div /> // stays
);
