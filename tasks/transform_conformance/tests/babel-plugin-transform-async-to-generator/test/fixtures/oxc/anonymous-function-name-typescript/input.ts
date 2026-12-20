const A = (async function () {}) as any;
const B = (async () => {}) satisfies object;
const C = (async function (a) {})!;
let D;
D = (async function (a) {}) as any;
const E = <any>(async () => {});
const F = ((async function () {}) as any);
const { G = (async function () {}) as any } = {};