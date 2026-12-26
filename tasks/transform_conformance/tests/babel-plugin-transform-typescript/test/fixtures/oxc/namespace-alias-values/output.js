let Values;
(function(_Values) {
  const answer = _Values.answer = 42;
})(Values || (Values = {}));
let Outer;
(function(_Outer) {
  var Live = Values.answer;
  _Outer.Live = Live;
})(Outer || (Outer = {}));
export var Kept = Values;
