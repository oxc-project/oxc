let receiver;
const other = {};

function getReceiver() {
  return this;
}

class Example {
  get #callback() {
    receiver = other;
    return getReceiver;
  }

  static get #staticCallback() {
    receiver = other;
    return getReceiver;
  }

  static check(instance) {
    receiver = instance;
    expect(receiver.#callback()).toBe(instance);
    receiver = instance;
    expect(receiver.#callback?.()).toBe(instance);
    receiver = instance;
    expect(receiver?.#callback()).toBe(instance);
    receiver = instance;
    expect(receiver?.#callback?.()).toBe(instance);
    receiver = instance;
    expect(receiver.#callback`tag`).toBe(instance);

    receiver = Example;
    expect(receiver.#staticCallback()).toBe(Example);
    receiver = Example;
    expect(receiver?.#staticCallback?.()).toBe(Example);
    receiver = Example;
    expect(receiver.#staticCallback`tag`).toBe(Example);

    receiver = null;
    expect(receiver?.#callback?.()).toBeUndefined();
  }
}

Example.check(new Example());

let active;
let reenter;
class Recursive {
  get #fn() {
    if (reenter) {
      const call = reenter;
      reenter = null;
      active = new Recursive();
      call();
    }
    return getReceiver;
  }

  direct(result = active.#fn()) { return result; }
  optional({ result = active.#fn?.().self } = {}) { return result; }
  tag(result = active.#fn`tag`) { return result; }
}

const first = new Recursive();
first.self = first;
for (const method of ["direct", "optional", "tag"]) {
  active = first;
  reenter = () => first[method]();
  expect(first[method]()).toBe(first);
}
