const simple = { ...source, __proto__: base };
const mixed = { ...source, a: first(), "__proto__": proto(), b: last(), ...rest };
const ordinary = { ...source, ["__proto__"]: value, __proto__, __proto__() {} };
