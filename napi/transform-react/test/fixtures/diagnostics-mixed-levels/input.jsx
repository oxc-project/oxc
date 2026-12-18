import { useEffect, useMemo, useRef, useState } from "react";

function Total({ price, quantity, onChange }) {
  const adjustment = useRef(0);
  const [total, setTotal] = useState(0);
  const line = useMemo(() => ({ price, quantity }), [price]);
  setTotal(line.price * line.quantity + adjustment.current);
  useEffect(() => onChange(total), [onChange]);
  return <div>{total}</div>;
}

// Lint should reach this hook violation after collecting warnings for Total.
function ConditionalHook({ enabled }) {
  if (enabled) useState(0);
  return null;
}
