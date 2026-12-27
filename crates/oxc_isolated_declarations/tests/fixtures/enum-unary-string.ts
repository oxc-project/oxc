export enum Coercion {
  Positive = +"42",
  Negative = -"23",
  Inverted = ~"4",
  Next = Positive + 1,
  Text = "12",
  Converted = +Text,
  Numeric = -23,
}
