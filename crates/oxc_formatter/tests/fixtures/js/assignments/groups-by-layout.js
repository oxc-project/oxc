// Chain: the inner sides are one group, broken together
window.FooClient.setVars = window.FooClient.something.setVars = window.FooClient.vars = { locale: "en" };
a = b = c;
// Chain tail of arrow functions
first = second = third = (argument) => (anotherArgument) => (yetAnotherArgument) => argument;

// The left side breaks
const { first: { nested, another }, second: { third = {} }, somethingElse } = someObject;
({ first: { nested, another }, second: { third = {} }, somethingElse } = someObject);

// The right side breaks after the operator
someObject.someProperty.someNestedProperty = anotherObject.anotherProperty || anotherObject.fallbackProperty;
someReallyLongThingStoredInAMapWithAReallyBigName[pageletID] = _someVariableThatWeAreCheckingForFalsiness(argument);
value = // prettier-ignore
  a  +  b;
value /* before */ = /* after */ "right";

const object = {
  a: someCondition && anotherCondition && yetAnotherCondition && theLastConditionOfAll,
  [computed /* c */]: 1,
  "quoted-key": class {},
};

// Printed without soft lines
test.each`
  a | b
  ${{ key: 1, "other-key": { nested: b = c, ...rest }, [computed]: d }} | ${(a = b = { c: 1 })}
  ${({ a: { b = 1 }, c }) => a} | ${{ aLongPropertyNameInTheTable: someFunction(argument, another), short: "value" }}
`("", () => {});
