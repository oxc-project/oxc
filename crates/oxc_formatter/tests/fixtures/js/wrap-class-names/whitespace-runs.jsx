// Runs of spaces collapse like any other whitespace, so what is measured is what is printed
// (and a second pass gives the same layout).
const a = <div className="aaaaaaaa    bbbbbbbb    cccccccc    dddddddd    eeeeeeee    ff" />;
const b = clsx("aaaa    bbbb    cccc");
const c = clsx("aaaaaaaa    bbbbbbbb    cccccccc    dddddddd    eeeeeeee    ffffffff    gg");
