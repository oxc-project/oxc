let someGlobal = false;

// React.memo() is the only top-level component.
export const Component = React.memo(function (props) {
  someGlobal = true;
  return <div>{props.text}</div>;
});
