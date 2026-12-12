// 🧪 Check positions in UTF-16 code units.
function ZeroSlots() {
  return 42;
}

function Unsupported({ value }) {
  using resource = null;
  return <div>{value}</div>;
}

function OptedOut({ value }) {
  "use no memo";
  return <div>{value}</div>;
}

function Bailout({ value }) {
  var local = value;
  return <div>{local}</div>;
}

function CompiledSibling({ value }) {
  return <div>{value}</div>;
}
