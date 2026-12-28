const pick = ({ [class { static key = "x" }.key]: value }) => value;

function outer(_Class) {
  {
    function inner(C = class { static [key()] = _Class }) {
      var _Class;
      return C;
    }
    return inner;
  }
}

function nested(f = (C = class { static x = 1 }) => C, g = () => class { static x = 2 }) {
  return [f, g];
}
