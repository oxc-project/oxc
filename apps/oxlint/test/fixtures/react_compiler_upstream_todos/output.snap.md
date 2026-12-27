# Exit code
1

# stdout
```
  x react(todo): (BuildHIR::lowerExpression) Handle BigIntLiteral expressions
   ,-[files/upstream-bailouts.tsx:7:42]
 6 |   const [label] = useState("total");
 7 |   return <span title={label}>{amount === 0n ? "empty" : "paid"}</span>;
   :                                          ^^
 8 | }
   `----
  help: Rewrite the highlighted code using syntax supported by React Compiler
  note: React Compiler skipped optimizing this component or hook. Additional guidance: https://react.dev/reference/eslint-plugin-react-hooks/lints/unsupported-syntax

  x react(todo): (BuildHIR::lowerExpression) Handle tagged template where cooked value is different from raw value
    ,-[files/upstream-bailouts.tsx:12:21]
 11 |   const [label] = useState("raw");
 12 |   const className = String.raw`a\b`;
    :                     ^^^^^^^^^^^^^^^
 13 |   return (
    `----
  help: Rewrite the highlighted code using syntax supported by React Compiler
  note: React Compiler skipped optimizing this component or hook. Additional guidance: https://react.dev/reference/eslint-plugin-react-hooks/lints/unsupported-syntax

  x react(todo): (BuildHIR::lowerExpression) Handle tagged template with interpolations
    ,-[files/upstream-bailouts.tsx:22:21]
 21 |   const [label] = useState("interpolated");
 22 |   const className = String.raw`a-${value}`;
    :                     ^^^^^^^^^^^^^^^^^^^^^^
 23 |   return (
    `----
  help: Rewrite the highlighted code using syntax supported by React Compiler
  note: React Compiler skipped optimizing this component or hook. Additional guidance: https://react.dev/reference/eslint-plugin-react-hooks/lints/unsupported-syntax

Found 0 warnings and 3 errors.
Finished in Xms on 1 file with 1 rules using X threads.
```

# stderr
```
```
