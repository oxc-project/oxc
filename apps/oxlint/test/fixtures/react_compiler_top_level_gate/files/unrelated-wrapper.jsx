import { wrap } from "./helpers";

let someGlobal = false;

export default wrap(function Wrapped(props) {
  someGlobal = true;
  return <div>{props.text}</div>;
});
