type read = () => number;
if (enabled) {
  function read(): number { return 1; }
}
read();

function run(fallback = read) {
  if (enabled) {
    function read(): number { return 2; }
  }
  return [fallback, () => read(), (read: number) => read];
}

function keep(value: number) {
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
