function outer(
  Component = function () {
    const [value] = useState(0);
    return value;
  },
) {
  return Component;
}
