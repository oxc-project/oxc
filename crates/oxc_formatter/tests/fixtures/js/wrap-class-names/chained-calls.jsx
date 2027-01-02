// A call on what a class function returns takes no class list: never wrapped
clsx(a).join("aaaa bbbb cccc dddd eeee ffff gggg hhhh iiii jjjj kkkk llll mmmm nnnn oooo pppp");
const x = <div className={clsx(a).join("aaaa bbbb cccc dddd eeee ffff gggg hhhh iiii jjjj kkkk llll")} />;

// A member access of a class function does: wrapped
clsx.foo("aaaa bbbb cccc dddd eeee ffff gggg hhhh iiii jjjj kkkk llll mmmm nnnn oooo pppp qqqq");
tw.div`aaaa bbbb cccc dddd eeee ffff gggg hhhh iiii jjjj kkkk llll mmmm nnnn oooo pppp qqqq`;
