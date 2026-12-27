if (enabled) {
  function read() {
    return 1;
  }
}
read();
function run(fallback = read) {
  if (enabled) {
    function read() {
      return 2;
    }
  }
  return [
    fallback,
    () => read(),
    (read) => read
  ];
}
function keep(value) {
  if (enabled) {
    function value() {}
    async function load() {}
    function* items() {}
  }
  return value;
}
function strict() {
  "use strict";
  if (enabled) {
    function local() {}
  }
}
var earlier;
if (enabled) {
  function earlier() {}
  function later() {}
}
var later;
later();
