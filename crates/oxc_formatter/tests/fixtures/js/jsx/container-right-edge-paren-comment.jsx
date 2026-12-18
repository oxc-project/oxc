// A comment in the dropped parens at the expression's right edge prints after
// the expression, so the container breaks around it on the first pass
// (DIVERGENCES.md#paren-comment-fixpoint)
<p>
  {ok ? b : (
    c // alternate
  )}
  {ok ? b : c ? d : (
    e // nested alternate
  )}
  {a + (
    b // binary
  )}
  {a && (
    b // logical
  )}
  {() => (
    x // arrow body
  )}
</p>;
<p a={a + (
  b // attribute
)} b={() => (
  x // attribute arrow
)} />;

// Kept inside the parens re-added around JSX, the container stays inline
<p>
  {ok ? <X /> : (
    c // JSX chain
  )}
  {ok ? b : (
    <b /> // JSX alternate
  )}
  {a && (
    <b /> // JSX right
  )}
  {() => (
    <div /> // JSX body
  )}
  {f(ok ? b : (
    c // call argument
  ))}
</p>;
