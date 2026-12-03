let a = true, b = 0, c = [0];
function async(...args: unknown[]) { return 0; }
type T = number;
let x = 0;

const asyncCall = a ? a ? async() : d => d : b;
const asyncCallArgument = a ? a ? async(b) : d => d : b;
const asyncCallSpread = a ? a ? async(...c) : d => d : b;
const escapedAsyncCall = a ? a ? as\u0079nc() : d => d : b;
const parenthesized = a ? a ? (b) : d => d : b;
const sequence = a ? a ? (x, b) : d => d : b;
const typeAssertion = a ? a ? <T>(b) : d => d : b;
const assignment = a ? a ? x = (b) : d => d : b;
const arrowBody = a ? y => a ? (y) : d => d : b;
const asyncArrowBody = a ? async y => a ? async(y) : d => d : b;
const tripleNested = a ? a ? a ? async() : d => d : b : b;
const nestedInAlternate = a ? a ? async() : d => d : a ? async() : d => d;
const nestedTwice = a ? a ? (b) : d => d : a ? (b) : d => d;
const typedArrow = a ? a ? async (): T => async() : d => d : b;
const literalReturnType = a ? a ? (b) : d => a ? (x): 0 => x : b : b;
const nestedArrowBodies = a ? a ? async() : d => a ? a ? async() : d => a ? a ? async() : d => 0 : b : b : b;
const nestedParenthesizedArrowBodies = a ? a ? (b) : d => a ? a ? (b) : d => a ? a ? (b) : d => 0 : b : b : b;
const alternateChain = a ? a ? (b) : d => d : a ? a ? (b) : d => d : a ? a ? (b) : d => d : b;
const nestedRetryScopes = a ? a ? (x) : d => d : (a ? a ? async() : d => d : b);

function* generator() {
  const yieldParenthesized = a ? yield (b) : d => d;
  const yieldAsyncSpread = a ? yield async(...c) : d => d;
  const yieldNested = a ? a ? yield (b) : d => d : b;
  const yieldDelegate = a ? yield* (c) : d => d;
  const yieldTyped = a ? 0 : yield (x): T => x;
}
