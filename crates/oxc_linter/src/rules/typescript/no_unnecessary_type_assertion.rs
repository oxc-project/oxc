use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use oxc_macros::declare_oxc_lint;

use crate::rule::{DefaultRuleConfig, Rule};

#[derive(Debug, Default, Clone, Deserialize)]
pub struct NoUnnecessaryTypeAssertion(Box<NoUnnecessaryTypeAssertionConfig>);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, Default)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct NoUnnecessaryTypeAssertionConfig {
    /// Whether to check literal const assertions like `'foo' as const`.
    /// When `false` (default), const assertions on literal types are not flagged.
    /// When `true`, these will be reported as unnecessary since the type is already a literal.
    pub check_literal_const_assertions: bool,

    /// Whether to keep assertions that `isolatedDeclarations` needs.
    /// When `true` and `isolatedDeclarations` is enabled, an assertion is not flagged when it
    /// gives an exported declaration the explicit type that declaration emit requires, such as
    /// a tagged template cast with `as string` in an exported object, where removing it
    /// causes TS9013.
    pub respect_isolated_declarations: bool,

    /// A list of type names to ignore when checking for unnecessary assertions.
    /// Type assertions to these types will not be flagged even if they appear unnecessary.
    /// Example: `["Foo", "Bar"]` to allow `x as Foo` or `x as Bar`.
    pub types_to_ignore: Vec<String>,
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// This rule disallows type assertions that do not change the type of an expression.
    ///
    /// ### Why is this bad?
    ///
    /// Type assertions that don't actually change the type of an expression are unnecessary and can be safely removed. They add visual noise without providing any benefit and may indicate confusion about TypeScript's type system.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```ts
    /// const str: string = 'hello';
    /// const redundant = str as string; // unnecessary, str is already string
    ///
    /// function getString(): string {
    ///   return 'hello';
    /// }
    /// const result = getString() as string; // unnecessary, getString() already returns string
    ///
    /// const num = 42;
    /// const alsoRedundant = num as 42; // unnecessary if TypeScript can infer literal type
    ///
    /// // Unnecessary assertion to wider type
    /// const literal = 'hello' as string;
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```ts
    /// const unknown: unknown = 'hello';
    /// const str = unknown as string; // necessary to narrow type
    ///
    /// const element = document.getElementById('myElement') as HTMLInputElement; // necessary for specific element type
    ///
    /// const obj = { name: 'John' };
    /// const name = obj.name as const; // necessary for literal type
    ///
    /// // No assertion needed
    /// const str2: string = 'hello';
    /// const num: number = 42;
    /// ```
    NoUnnecessaryTypeAssertion(tsgolint),
    typescript,
    suspicious,
    recommended,
    fix,
    config = NoUnnecessaryTypeAssertionConfig,
    version = "1.12.0",
    short_description =
        "This rule disallows type assertions that do not change the type of an expression.",
);

impl Rule for NoUnnecessaryTypeAssertion {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn to_configuration(&self) -> Option<Result<serde_json::Value, serde_json::Error>> {
        Some(serde_json::to_value(&*self.0))
    }
}
