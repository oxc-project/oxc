// A form feed is no JSX whitespace (only space, tab and line breaks are): it stays inside its word
const x = <p>ab</p>;
const y = (
  <div>
    some long text holding ab form feed inside it, which wraps past the print width limit
  </div>
);
