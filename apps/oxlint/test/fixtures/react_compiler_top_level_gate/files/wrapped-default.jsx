import { forwardRef, memo } from "react";

let someGlobal = false;

export default memo(
  forwardRef(function Wrapped(props, ref) {
    someGlobal = true;
    return <div ref={ref}>{props.text}</div>;
  }),
);
