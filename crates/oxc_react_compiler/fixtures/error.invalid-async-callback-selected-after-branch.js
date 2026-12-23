// When skip is false, the selected callback calls increment after await.
// The compiler should report an async reassignment at count++. If the radix
// node for callbacks.run reuses the address of a freed node from the noop
// branch, a traversal that remembers visited addresses skips it and misses
// the fact that select can return callbacks.run.
function Component({skip}) {
  let count = 0;
  const increment = () => count++;
  const select = callbacks => {
    if (skip) return callbacks.noop;
    return callbacks.run;
  };
  select({
    noop: () => {},
    run: async () => { await 0; increment(); },
  })();
  return null;
}
