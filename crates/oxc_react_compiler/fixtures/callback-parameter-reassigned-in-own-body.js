function TagInput({ draft, onChange }) {
  const add = (name) => {
    name = name.trim();
    return onChange((items) => [...items, name]);
  };
  return add(draft);
}


const sproutInputs = [
  [{draft: ' a ', onChange: (update) => update(['x'])}],
  [{draft: ' b ', onChange: (update) => update(['y'])}],
];
export const FIXTURE_ENTRYPOINT = {
  fn: args => {
    "use no memo";
    return TagInput(...args);
  },
  params: [sproutInputs[0]],
  sequentialRenders: [sproutInputs[0], sproutInputs[0], ...sproutInputs.slice(1), sproutInputs.at(-1), sproutInputs[0]],
};
