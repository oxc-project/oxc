// A template printed on one line keeps its `${}` flat: the class list inside stays on one line
const t = `foo ${<div className="aaaa bbbb cccc dddd eeee ffff gggg hhhh iiii jjjj kkkk llll mmmm" />} bar`;
const h = html`<div>${<div className="aaaa bbbb cccc dddd eeee ffff gggg hhhh iiii jjjj kkkk llll mmmm" />}</div>`;

describe.each`
  a    | b
  ${<div className="aaaa bbbb cccc dddd eeee ffff gggg hhhh iiii jjjj kkkk llll mmmm nnnn" />} | ${1}
`("table", () => {});

// A `${}` laid out across lines (a line break in its source): the class string inside wraps
const c = clsx(`foo ${
  cond ? "aaaa bbbb cccc dddd eeee ffff gggg hhhh iiii jjjj kkkk llll mmmm nnnn oooo" : ""
} bar`);
