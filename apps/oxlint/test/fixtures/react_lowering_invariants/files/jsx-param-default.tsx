export function Component(x = <div />) {
  try {
    foo();
  } catch ({ a }) {
    bar(a);
  }
  return x;
}
