let a: (?A)[];
let b: (?A)["x"];
let c: (?A) | B;
let d: (?A) & B;
let e: ?(?A);
let f: (?A) extends B ? C : D;
let g: ("a"?)[];
let h: ("a"?) | B;
let i: A extends ("a"?) ? C : D;

let j: !("a" | "b")[];
let k: ?(A & B);
let l: ("a" | "b")?;
let m: ?(() => void);
let n: !(keyof A);
let o: ?(A extends B ? C : D);

let p: !A[];
let q: ?A[];
let r: A | ?B;
let s: B | "a"?;
let t: ?A | B;
let u: ("a"!)[];
let v: ?A?;
let w: A & ?B;
let x: A & B?;
let y: keyof A?;
let z: [...?A];
let aa: "a"? extends B ? C : D;
