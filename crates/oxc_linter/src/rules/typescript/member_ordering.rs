use std::{borrow::Cow, cmp::Ordering, fmt};

use cow_utils::CowUtils;
use rustc_hash::FxHashMap;
use schemars::JsonSchema;
use serde::Deserialize;
use smallvec::SmallVec;

use oxc_ast::{AstKind, ast::*};
use oxc_ast_visit::{VisitJs, walk_js};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};

use crate::{
    AstNode,
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
};

fn incorrect_group_order_diagnostic(span: Span, name: &str, rank: &str) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!("Member {name} should be declared before all {rank} definitions."))
        .with_help("Reorder the members to match the configured member order.")
        .with_label(span)
}

fn incorrect_order_diagnostic(span: Span, member: &str, before_member: &str) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!(
        "Member {member} should be declared before member {before_member}."
    ))
    .with_help("Sort the members in the configured alphabetical order.")
    .with_label(span)
}

fn incorrect_required_members_order_diagnostic(
    span: Span,
    member: &str,
    optional_or_required: &str,
) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!(
        "Member {member} should be declared after all {optional_or_required} members."
    ))
    .with_help("Group optional and required members according to `optionalityOrder`.")
    .with_label(span)
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct MemberOrderingConfig {
    /// Which ordering to enforce for classes. Falls back to `default`.
    classes: Option<OrderConfig>,
    /// Which ordering to enforce for class expressions. Falls back to `default`.
    class_expressions: Option<OrderConfig>,
    /// The ordering to enforce when a more specific option is not set.
    /// Defaults to the built-in order (fields, constructors, accessors, methods).
    default: Option<OrderConfig>,
    /// Which ordering to enforce for interfaces. Falls back to `default`.
    interfaces: Option<OrderConfig>,
    /// Which ordering to enforce for type literals. Falls back to `default`.
    type_literals: Option<OrderConfig>,
}

impl Default for MemberOrderingConfig {
    fn default() -> Self {
        Self {
            classes: None,
            class_expressions: None,
            default: Some(OrderConfig::MemberTypes(default_member_types())),
            interfaces: None,
            type_literals: None,
        }
    }
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(untagged)]
enum OrderConfig {
    /// Disable ordering checks.
    Never(NeverKeyword),
    /// A list of member types (or groups of member types) in the expected order.
    MemberTypes(MemberTypeList),
    /// A detailed configuration.
    Sorted(SortedOrderConfig),
}

#[derive(Debug, Clone, Copy, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
enum NeverKeyword {
    Never,
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(untagged)]
enum MemberTypesConfig {
    Never(NeverKeyword),
    List(MemberTypeList),
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SortedOrderConfig {
    /// The member types in the expected order, or `"never"` to skip group ordering.
    member_types: Option<MemberTypesConfig>,
    /// Where to place optional members relative to required ones.
    /// When unset, optional and required members may be intermixed.
    optionality_order: Option<OptionalityOrder>,
    /// How to sort members within each group. Defaults to `"as-written"`.
    order: Option<Order>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
enum OptionalityOrder {
    OptionalFirst,
    RequiredFirst,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
enum Order {
    AsWritten,
    Alphabetically,
    AlphabeticallyCaseInsensitive,
    Natural,
    NaturalCaseInsensitive,
}

/// A member type such as `"public-static-field"`, or an array of member types
/// that share one rank.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(untagged)]
enum RawMemberType {
    One(String),
    Many(Vec<String>),
}

#[derive(Debug, Clone, Deserialize)]
#[serde(try_from = "RawMemberType")]
struct MemberTypeEntry {
    groups: Vec<MemberGroup>,
}

impl MemberTypeEntry {
    /// Human-readable form used in diagnostics, e.g. `public instance method`.
    fn label(&self) -> String {
        self.groups.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ")
    }
}

impl JsonSchema for MemberTypeEntry {
    fn schema_name() -> String {
        RawMemberType::schema_name()
    }

    fn json_schema(r#gen: &mut schemars::r#gen::SchemaGenerator) -> schemars::schema::Schema {
        RawMemberType::json_schema(r#gen)
    }
}

impl TryFrom<RawMemberType> for MemberTypeEntry {
    type Error = String;

    fn try_from(raw: RawMemberType) -> Result<Self, Self::Error> {
        let names = match raw {
            RawMemberType::One(name) => vec![name],
            RawMemberType::Many(names) => names,
        };
        let groups = names
            .iter()
            .map(|name| {
                MemberGroup::parse(name).ok_or_else(|| format!("Invalid member type `{name}`"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self { groups })
    }
}

/// An ordered list of member types, with a precomputed group -> rank lookup.
#[derive(Debug, Clone, Deserialize)]
#[serde(from = "Vec<MemberTypeEntry>")]
struct MemberTypeList {
    entries: Vec<MemberTypeEntry>,
    ranks: FxHashMap<MemberGroup, usize>,
}

impl From<Vec<MemberTypeEntry>> for MemberTypeList {
    fn from(entries: Vec<MemberTypeEntry>) -> Self {
        let mut ranks = FxHashMap::default();
        for (rank, entry) in entries.iter().enumerate() {
            for &group in &entry.groups {
                ranks.entry(group).or_insert(rank);
            }
        }
        Self { entries, ranks }
    }
}

impl JsonSchema for MemberTypeList {
    fn schema_name() -> String {
        <Vec<MemberTypeEntry>>::schema_name()
    }

    fn json_schema(r#gen: &mut schemars::r#gen::SchemaGenerator) -> schemars::schema::Schema {
        <Vec<MemberTypeEntry>>::json_schema(r#gen)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Kind {
    ReadonlySignature,
    Signature,
    ReadonlyField,
    Field,
    Method,
    CallSignature,
    Constructor,
    Accessor,
    Get,
    Set,
    StaticInitialization,
}

impl Kind {
    fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "readonly-signature" => Self::ReadonlySignature,
            "signature" => Self::Signature,
            "readonly-field" => Self::ReadonlyField,
            "field" => Self::Field,
            "method" => Self::Method,
            "call-signature" => Self::CallSignature,
            "constructor" => Self::Constructor,
            "accessor" => Self::Accessor,
            "get" => Self::Get,
            "set" => Self::Set,
            "static-initialization" => Self::StaticInitialization,
            _ => return None,
        })
    }

    fn label(self) -> &'static str {
        match self {
            Self::ReadonlySignature => "readonly signature",
            Self::Signature => "signature",
            Self::ReadonlyField => "readonly field",
            Self::Field => "field",
            Self::Method => "method",
            Self::CallSignature => "call signature",
            Self::Constructor => "constructor",
            Self::Accessor => "accessor",
            Self::Get => "get",
            Self::Set => "set",
            Self::StaticInitialization => "static initialization",
        }
    }

    fn can_be_decorated(self) -> bool {
        matches!(
            self,
            Self::ReadonlyField
                | Self::Field
                | Self::Method
                | Self::Accessor
                | Self::Get
                | Self::Set
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Accessibility {
    Public,
    Protected,
    Private,
    HashPrivate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Scope {
    Static,
    Instance,
    Abstract,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Modifier {
    Scope(Scope),
    Decorated,
}

/// One member group such as `public-static-field`, `decorated-method` or `constructor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct MemberGroup {
    accessibility: Option<Accessibility>,
    modifier: Option<Modifier>,
    kind: Kind,
}

impl MemberGroup {
    fn parse(s: &str) -> Option<Self> {
        let group = if let Some(kind) = Kind::parse(s) {
            Self { accessibility: None, modifier: None, kind }
        } else {
            let (accessibility, rest) = [
                ("public-", Accessibility::Public),
                ("protected-", Accessibility::Protected),
                ("private-", Accessibility::Private),
                ("#private-", Accessibility::HashPrivate),
            ]
            .into_iter()
            .find_map(|(prefix, acc)| s.strip_prefix(prefix).map(|rest| (Some(acc), rest)))
            .unwrap_or((None, s));

            if let Some(kind) = Kind::parse(rest) {
                Self { accessibility, modifier: None, kind }
            } else {
                let (modifier, rest) = [
                    ("static-", Modifier::Scope(Scope::Static)),
                    ("instance-", Modifier::Scope(Scope::Instance)),
                    ("abstract-", Modifier::Scope(Scope::Abstract)),
                    ("decorated-", Modifier::Decorated),
                ]
                .into_iter()
                .find_map(|(prefix, modifier)| rest.strip_prefix(prefix).map(|r| (modifier, r)))?;
                Self { accessibility, modifier: Some(modifier), kind: Kind::parse(rest)? }
            }
        };
        group.is_valid().then_some(group)
    }

    /// Mirrors the set of member types accepted by typescript-eslint.
    fn is_valid(self) -> bool {
        let Self { accessibility, modifier, kind } = self;
        let is_hash_private = accessibility == Some(Accessibility::HashPrivate);
        match modifier {
            None => {
                accessibility.is_none()
                    || match kind {
                        Kind::ReadonlySignature
                        | Kind::Signature
                        | Kind::StaticInitialization
                        | Kind::CallSignature => false,
                        Kind::Constructor => !is_hash_private,
                        _ => true,
                    }
            }
            Some(Modifier::Decorated) => kind.can_be_decorated() && !is_hash_private,
            Some(Modifier::Scope(scope)) => match kind {
                Kind::Constructor
                | Kind::ReadonlySignature
                | Kind::Signature
                | Kind::CallSignature => false,
                _ => {
                    let is_private =
                        matches!(accessibility, Some(Accessibility::Private)) || is_hash_private;
                    scope != Scope::Abstract || !is_private
                }
            },
        }
    }
}

impl fmt::Display for MemberGroup {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(accessibility) = self.accessibility {
            f.write_str(match accessibility {
                Accessibility::Public => "public ",
                Accessibility::Protected => "protected ",
                Accessibility::Private => "private ",
                Accessibility::HashPrivate => "#private ",
            })?;
        }
        if let Some(modifier) = self.modifier {
            f.write_str(match modifier {
                Modifier::Scope(Scope::Static) => "static ",
                Modifier::Scope(Scope::Instance) => "instance ",
                Modifier::Scope(Scope::Abstract) => "abstract ",
                Modifier::Decorated => "decorated ",
            })?;
        }
        f.write_str(self.kind.label())
    }
}

fn default_member_types() -> MemberTypeList {
    const PER_KIND: [&str; 22] = [
        "public-static-K",
        "protected-static-K",
        "private-static-K",
        "#private-static-K",
        "public-decorated-K",
        "protected-decorated-K",
        "private-decorated-K",
        "public-instance-K",
        "protected-instance-K",
        "private-instance-K",
        "#private-instance-K",
        "public-abstract-K",
        "protected-abstract-K",
        "public-K",
        "protected-K",
        "private-K",
        "#private-K",
        "static-K",
        "instance-K",
        "abstract-K",
        "decorated-K",
        "K",
    ];
    fn per_kind(kind: &'static str) -> impl Iterator<Item = String> {
        PER_KIND.iter().map(move |t| t.cow_replace('K', kind).into_owned())
    }

    ["signature", "call-signature"]
        .into_iter()
        .map(String::from)
        .chain(per_kind("field"))
        .chain(std::iter::once(String::from("static-initialization")))
        .chain(
            ["public-constructor", "protected-constructor", "private-constructor", "constructor"]
                .into_iter()
                .map(String::from),
        )
        .chain(per_kind("accessor"))
        .chain(per_kind("get"))
        .chain(per_kind("set"))
        .chain(per_kind("method"))
        .map(|name| MemberTypeEntry::try_from(RawMemberType::One(name)).unwrap())
        .collect::<Vec<_>>()
        .into()
}

#[derive(Debug, Default, Clone, Deserialize)]
pub struct MemberOrdering(Box<MemberOrderingConfig>);

impl std::ops::Deref for MemberOrdering {
    type Target = MemberOrderingConfig;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

// See <https://github.com/oxc-project/oxc/issues/6050> for documentation details.
declare_oxc_lint!(
    /// ### What it does
    ///
    /// Requires a consistent declaration order for the members of classes, interfaces and
    /// type literals, e.g. fields before constructors before methods, or public members
    /// before protected and private ones.
    ///
    /// ### Why is this bad?
    ///
    /// A consistent member order makes classes and types easier to scan, and keeps
    /// the public API of a class at the top where readers look first.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule with the default options:
    /// ```ts
    /// class Foo {
    ///   private bar(): void {}
    ///   public baz(): void {}
    /// }
    /// ```
    ///
    /// Examples of **correct** code for this rule with the default options:
    /// ```ts
    /// class Foo {
    ///   public baz(): void {}
    ///   private bar(): void {}
    /// }
    /// ```
    ///
    /// Examples of **incorrect** code for this rule with
    /// `{ "default": { "memberTypes": ["public-method", "protected-method", "private-method"] } }`:
    /// ```ts
    /// class Foo {
    ///   private bar(): void {}
    ///   protected baz(): void {}
    ///   public qux(): void {}
    /// }
    /// ```
    ///
    /// Examples of **correct** code for this rule with
    /// `{ "default": { "memberTypes": ["public-method", "protected-method", "private-method"] } }`:
    /// ```ts
    /// class Foo {
    ///   public qux(): void {}
    ///   protected baz(): void {}
    ///   private bar(): void {}
    /// }
    /// ```
    ///
    /// ### Notes
    ///
    /// Unlike the typescript-eslint rule, this rule never applies fixes.
    MemberOrdering,
    typescript,
    style,
    none,
    config = MemberOrderingConfig,
    version = "next",
    short_description = "Require a consistent member declaration order.",
);

impl Rule for MemberOrdering {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        let mut rule = DefaultRuleConfig::<Self>::from_value(value)?.into_inner();
        let config = &mut *rule.0;

        // Like typescript-eslint, a `default` object without `memberTypes` keeps the built-in order.
        if let Some(OrderConfig::Sorted(sorted)) = &mut config.default
            && sorted.member_types.is_none()
        {
            sorted.member_types = Some(MemberTypesConfig::List(default_member_types()));
        }

        for order in [&config.interfaces, &config.type_literals].into_iter().flatten() {
            validate_type_members_config(order)?;
        }
        Ok(rule)
    }

    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        match node.kind() {
            AstKind::Class(class) => {
                let specific =
                    if class.is_expression() { &self.class_expressions } else { &self.classes };
                let Some(order) = specific.as_ref().or(self.default.as_ref()) else { return };
                validate_members_order(
                    class.body.body.iter().map(MemberRef::Class),
                    order,
                    true,
                    ctx,
                );
            }
            AstKind::TSInterfaceDeclaration(decl) => {
                let Some(order) = self.interfaces.as_ref().or(self.default.as_ref()) else {
                    return;
                };
                let members = decl.body.body.iter().map(MemberRef::Signature);
                validate_members_order(members, order, false, ctx);
            }
            AstKind::TSTypeLiteral(literal) => {
                let Some(order) = self.type_literals.as_ref().or(self.default.as_ref()) else {
                    return;
                };
                let members = literal.members.iter().map(MemberRef::Signature);
                validate_members_order(members, order, false, ctx);
            }
            _ => {}
        }
    }
}

/// Interfaces and type literals only support a subset of member types.
fn validate_type_members_config(order: &OrderConfig) -> Result<(), serde_json::error::Error> {
    let (OrderConfig::MemberTypes(list)
    | OrderConfig::Sorted(SortedOrderConfig {
        member_types: Some(MemberTypesConfig::List(list)),
        ..
    })) = order
    else {
        return Ok(());
    };
    let supported = |group: &MemberGroup| {
        group.accessibility.is_none()
            && group.modifier.is_none()
            && matches!(
                group.kind,
                Kind::ReadonlySignature
                    | Kind::Signature
                    | Kind::ReadonlyField
                    | Kind::Field
                    | Kind::Method
                    | Kind::Constructor
            )
    };
    if let Some(entry) = list.entries.iter().find(|entry| !entry.groups.iter().all(supported)) {
        return Err(<serde_json::Error as serde::de::Error>::custom(format!(
            "Member type `{}` is not supported for interfaces and type literals",
            entry.label().cow_replace(' ', "-")
        )));
    }
    Ok(())
}

#[derive(Clone, Copy)]
enum MemberRef<'a, 'b> {
    Class(&'b ClassElement<'a>),
    Signature(&'b TSSignature<'a>),
}

fn is_function_value(value: Option<&Expression<'_>>) -> bool {
    matches!(
        value,
        Some(Expression::FunctionExpression(_) | Expression::ArrowFunctionExpression(_))
    )
}

fn key_name<'a>(key: &PropertyKey<'a>, ctx: &LintContext<'a>) -> Cow<'a, str> {
    match key.name() {
        Some(name) => Cow::Owned(name.display().to_string()),
        None => Cow::Borrowed(ctx.source_range(key.span())),
    }
}

impl<'a, 'b> MemberRef<'a, 'b> {
    fn kind(self) -> Kind {
        let readonly_field =
            |readonly: bool| if readonly { Kind::ReadonlyField } else { Kind::Field };
        let signature = |readonly: bool| {
            if readonly { Kind::ReadonlySignature } else { Kind::Signature }
        };
        match self {
            Self::Class(element) => match element {
                ClassElement::StaticBlock(_) => Kind::StaticInitialization,
                ClassElement::MethodDefinition(method) => match method.kind {
                    MethodDefinitionKind::Constructor => Kind::Constructor,
                    MethodDefinitionKind::Method => Kind::Method,
                    MethodDefinitionKind::Get => Kind::Get,
                    MethodDefinitionKind::Set => Kind::Set,
                },
                ClassElement::PropertyDefinition(prop) => {
                    if prop.r#type == PropertyDefinitionType::PropertyDefinition
                        && is_function_value(prop.value.as_ref())
                    {
                        Kind::Method
                    } else {
                        readonly_field(prop.readonly)
                    }
                }
                ClassElement::AccessorProperty(_) => Kind::Accessor,
                ClassElement::TSIndexSignature(sig) => signature(sig.readonly),
            },
            Self::Signature(sig) => match sig {
                TSSignature::TSIndexSignature(sig) => signature(sig.readonly),
                TSSignature::TSPropertySignature(prop) => readonly_field(prop.readonly),
                TSSignature::TSCallSignatureDeclaration(_) => Kind::CallSignature,
                TSSignature::TSConstructSignatureDeclaration(_) => Kind::Constructor,
                TSSignature::TSMethodSignature(method) => match method.kind {
                    TSMethodSignatureKind::Method => Kind::Method,
                    TSMethodSignatureKind::Get => Kind::Get,
                    TSMethodSignatureKind::Set => Kind::Set,
                },
            },
        }
    }

    fn name(self, ctx: &LintContext<'a>) -> Cow<'a, str> {
        match self {
            Self::Class(element) => match element {
                ClassElement::StaticBlock(_) => Cow::Borrowed("static block"),
                ClassElement::MethodDefinition(method) => {
                    if method.kind == MethodDefinitionKind::Constructor {
                        Cow::Borrowed("constructor")
                    } else {
                        key_name(&method.key, ctx)
                    }
                }
                ClassElement::PropertyDefinition(prop) => key_name(&prop.key, ctx),
                ClassElement::AccessorProperty(prop) => key_name(&prop.key, ctx),
                ClassElement::TSIndexSignature(sig) => Cow::Borrowed(sig.parameter.name.as_str()),
            },
            Self::Signature(sig) => match sig {
                TSSignature::TSIndexSignature(sig) => Cow::Borrowed(sig.parameter.name.as_str()),
                TSSignature::TSPropertySignature(prop) => key_name(&prop.key, ctx),
                TSSignature::TSCallSignatureDeclaration(_) => Cow::Borrowed("call"),
                TSSignature::TSConstructSignatureDeclaration(_) => Cow::Borrowed("new"),
                TSSignature::TSMethodSignature(method) => key_name(&method.key, ctx),
            },
        }
    }

    fn is_optional(self) -> bool {
        match self {
            Self::Class(ClassElement::MethodDefinition(method)) => method.optional,
            Self::Class(ClassElement::PropertyDefinition(prop)) => prop.optional,
            Self::Signature(TSSignature::TSPropertySignature(prop)) => prop.optional,
            Self::Signature(TSSignature::TSMethodSignature(method)) => method.optional,
            _ => false,
        }
    }

    fn initializer(self) -> Option<&'b Expression<'a>> {
        match self {
            Self::Class(ClassElement::PropertyDefinition(prop)) => prop.value.as_ref(),
            Self::Class(ClassElement::AccessorProperty(prop)) => prop.value.as_ref(),
            _ => None,
        }
    }

    fn span(self) -> Span {
        match self {
            Self::Class(element) => element.span(),
            Self::Signature(sig) => sig.span(),
        }
    }

    fn accessibility(self) -> Accessibility {
        let (declared, key) = match self {
            Self::Class(ClassElement::MethodDefinition(method)) => {
                (method.accessibility, Some(&method.key))
            }
            Self::Class(ClassElement::PropertyDefinition(prop)) => {
                (prop.accessibility, Some(&prop.key))
            }
            Self::Class(ClassElement::AccessorProperty(prop)) => {
                (prop.accessibility, Some(&prop.key))
            }
            _ => (None, None),
        };
        match declared {
            Some(TSAccessibility::Protected) => Accessibility::Protected,
            Some(TSAccessibility::Private) => Accessibility::Private,
            None if key.is_some_and(PropertyKey::is_private_identifier) => {
                Accessibility::HashPrivate
            }
            Some(TSAccessibility::Public) | None => Accessibility::Public,
        }
    }

    fn scope(self) -> Scope {
        let (is_static, is_abstract) = match self {
            Self::Class(ClassElement::MethodDefinition(method)) => {
                (method.r#static, method.r#type == MethodDefinitionType::TSAbstractMethodDefinition)
            }
            Self::Class(ClassElement::PropertyDefinition(prop)) => {
                (prop.r#static, prop.r#type == PropertyDefinitionType::TSAbstractPropertyDefinition)
            }
            Self::Class(ClassElement::AccessorProperty(prop)) => {
                (prop.r#static, prop.r#type == AccessorPropertyType::TSAbstractAccessorProperty)
            }
            Self::Class(ClassElement::TSIndexSignature(sig)) => (sig.r#static, false),
            _ => (false, false),
        };
        if is_static {
            Scope::Static
        } else if is_abstract {
            Scope::Abstract
        } else {
            Scope::Instance
        }
    }

    fn is_decorated(self) -> bool {
        match self {
            Self::Class(ClassElement::MethodDefinition(method)) => !method.decorators.is_empty(),
            Self::Class(ClassElement::PropertyDefinition(prop)) => !prop.decorators.is_empty(),
            Self::Class(ClassElement::AccessorProperty(prop)) => !prop.decorators.is_empty(),
            _ => false,
        }
    }

    /// Overload signatures and `declare`d methods have no body and are ignored.
    fn is_ignored(self) -> bool {
        matches!(
            self,
            Self::Class(ClassElement::MethodDefinition(method))
                if method.r#type == MethodDefinitionType::MethodDefinition
                    && method.value.body.is_none()
        )
    }

    /// Rank of the first configured entry matching this member (most specific group first), or `-1`.
    fn rank(self, order: &MemberTypeList, supports_modifiers: bool) -> i32 {
        if self.is_ignored() {
            return -1;
        }
        let kind = self.kind();
        let accessibility = Some(self.accessibility());
        let group = |accessibility, modifier, kind| MemberGroup { accessibility, modifier, kind };
        let mut candidates: SmallVec<[MemberGroup; 12]> = SmallVec::new();

        if supports_modifiers {
            if self.is_decorated() && kind.can_be_decorated() {
                candidates.push(group(accessibility, Some(Modifier::Decorated), kind));
                candidates.push(group(None, Some(Modifier::Decorated), kind));
                if kind == Kind::ReadonlyField {
                    candidates.push(group(accessibility, Some(Modifier::Decorated), Kind::Field));
                    candidates.push(group(None, Some(Modifier::Decorated), Kind::Field));
                }
            }

            if !matches!(
                kind,
                Kind::ReadonlySignature | Kind::Signature | Kind::StaticInitialization
            ) {
                if kind != Kind::Constructor {
                    let scope = Some(Modifier::Scope(self.scope()));
                    candidates.push(group(accessibility, scope, kind));
                    candidates.push(group(None, scope, kind));
                    if kind == Kind::ReadonlyField {
                        candidates.push(group(accessibility, scope, Kind::Field));
                        candidates.push(group(None, scope, Kind::Field));
                    }
                }
                candidates.push(group(accessibility, None, kind));
                if kind == Kind::ReadonlyField {
                    candidates.push(group(accessibility, None, Kind::Field));
                }
            }
        }

        candidates.push(group(None, None, kind));
        match kind {
            Kind::ReadonlySignature => candidates.push(group(None, None, Kind::Signature)),
            Kind::ReadonlyField => candidates.push(group(None, None, Kind::Field)),
            _ => {}
        }

        candidates
            .iter()
            .find_map(|candidate| order.ranks.get(candidate))
            .map_or(-1, |&rank| i32::try_from(rank).unwrap_or(i32::MAX))
    }
}

struct Entry<'a, 'b> {
    member: MemberRef<'a, 'b>,
    rank: i32,
}

fn validate_members_order<'a: 'b, 'b>(
    members: impl Iterator<Item = MemberRef<'a, 'b>>,
    order_config: &OrderConfig,
    supports_modifiers: bool,
    ctx: &LintContext<'a>,
) {
    let (member_types, order, optionality_order) = match order_config {
        OrderConfig::Never(_) => return,
        OrderConfig::MemberTypes(types) => (Some(types), Order::AsWritten, None),
        OrderConfig::Sorted(sorted) => (
            match &sorted.member_types {
                Some(MemberTypesConfig::List(types)) => Some(types),
                // `"never"` and an unset `memberTypes` both skip group ordering
                Some(MemberTypesConfig::Never(_)) | None => None,
            },
            sorted.order.unwrap_or(Order::AsWritten),
            sorted.optionality_order,
        ),
    };

    let entries = members
        .map(|member| Entry {
            member,
            rank: member_types.map_or(-1, |types| member.rank(types, supports_modifiers)),
        })
        .collect::<Vec<_>>();

    let validator = Validator { ctx, entries, member_types, order, optionality_order };
    validator.validate();
}

struct Validator<'c, 'a, 'b> {
    ctx: &'c LintContext<'a>,
    entries: Vec<Entry<'a, 'b>>,
    member_types: Option<&'c MemberTypeList>,
    order: Order,
    optionality_order: Option<OptionalityOrder>,
}

impl<'a> Validator<'_, 'a, '_> {
    fn validate(&self) {
        let all: Vec<usize> = (0..self.entries.len()).collect();

        let Some(optionality_order) = self.optionality_order else {
            self.check_order(&all, &all);
            return;
        };

        let switch_index =
            (1..all.len()).find(|&i| self.is_optional(all[i]) != self.is_optional(all[i - 1]));

        if let Some(switch_index) = switch_index {
            if !self.check_required_order(&all, switch_index, optionality_order) {
                return;
            }
            self.check_order(&all[..switch_index], &all);
            self.check_order(&all[switch_index..], &all);
        } else {
            self.check_order(&all, &all);
        }
    }

    fn is_optional(&self, index: usize) -> bool {
        self.entries[index].member.is_optional()
    }

    fn name(&self, index: usize) -> Cow<'a, str> {
        self.entries[index].member.name(self.ctx)
    }

    fn has_alpha_sort(&self) -> bool {
        self.order != Order::AsWritten
    }

    fn check_order(&self, member_set: &[usize], all_members: &[usize]) {
        if self.member_types.is_some() {
            let Some(groups) = self.check_group_sort(member_set) else {
                self.check_alpha_sort_for_all_members(all_members);
                return;
            };
            if self.has_alpha_sort() {
                for group in &groups {
                    self.check_alpha_sort(group);
                }
            }
        } else if self.has_alpha_sort() {
            self.check_alpha_sort(member_set);
        }
    }

    fn check_alpha_sort_for_all_members(&self, member_set: &[usize]) {
        if self.has_alpha_sort() {
            for group in self.group_members_by_type(member_set) {
                self.check_alpha_sort(&group);
            }
        }
    }

    /// Returns the members grouped by rank, or `None` when a group is out of order.
    fn check_group_sort(&self, members: &[usize]) -> Option<Vec<Vec<usize>>> {
        let member_types = self.member_types?;
        let mut previous_ranks: Vec<i32> = Vec::new();
        let mut groups: Vec<Vec<usize>> = Vec::new();
        let mut is_correctly_sorted = true;

        for &index in members {
            let entry = &self.entries[index];
            let rank = entry.rank;
            if rank == -1 {
                continue;
            }

            let last_rank = previous_ranks.last().copied();
            if last_rank.is_some_and(|last| rank < last) {
                self.ctx.diagnostic(incorrect_group_order_diagnostic(
                    entry.member.span(),
                    &self.name(index),
                    &lowest_rank_label(&previous_ranks, rank, member_types),
                ));
                is_correctly_sorted = false;
            } else if last_rank == Some(rank) {
                if let Some(group) = groups.last_mut() {
                    group.push(index);
                }
            } else {
                previous_ranks.push(rank);
                groups.push(vec![index]);
            }
        }

        is_correctly_sorted.then_some(groups)
    }

    /// Groups runs of members with the same rank (the last member is never added, like upstream).
    fn group_members_by_type(&self, members: &[usize]) -> Vec<Vec<usize>> {
        let mut groups: Vec<Vec<usize>> = Vec::new();
        let mut previous_rank: Option<i32> = None;
        for window in members.windows(2) {
            let (current, next) = (window[0], window[1]);
            let current_rank = self.entries[current].rank;
            if previous_rank == Some(current_rank) {
                if let Some(group) = groups.last_mut() {
                    group.push(current);
                }
            } else if current_rank == self.entries[next].rank {
                groups.push(vec![current]);
                previous_rank = Some(current_rank);
            }
        }
        groups
    }

    fn check_alpha_sort(&self, members: &[usize]) {
        let mut previous_name = Cow::Borrowed("");
        let mut previous_position = 0;

        for (position, &index) in members.iter().enumerate() {
            let name = self.name(index);
            if name.is_empty() {
                continue;
            }

            if self.is_out_of_order(&name, &previous_name) {
                if self.is_blocked_by_earlier_member_references(
                    members,
                    position,
                    previous_position,
                ) {
                    continue;
                }
                self.ctx.diagnostic(incorrect_order_diagnostic(
                    self.entries[index].member.span(),
                    &name,
                    &previous_name,
                ));
            }

            previous_name = name;
            previous_position = position;
        }
    }

    fn is_out_of_order(&self, name: &str, previous_name: &str) -> bool {
        if name == previous_name {
            return false;
        }
        match self.order {
            Order::AsWritten => false,
            Order::Alphabetically => name < previous_name,
            Order::AlphabeticallyCaseInsensitive => {
                name.cow_to_lowercase() < previous_name.cow_to_lowercase()
            }
            Order::Natural => natord::compare(name, previous_name) != Ordering::Greater,
            Order::NaturalCaseInsensitive => {
                natord::compare(&name.cow_to_lowercase(), &previous_name.cow_to_lowercase())
                    != Ordering::Greater
            }
        }
    }

    /// Moving a member before another one must not change which `this.x` reads are initialized.
    fn is_blocked_by_earlier_member_references(
        &self,
        members: &[usize],
        position: usize,
        from_position: usize,
    ) -> bool {
        let Some(initializer) = self.entries[members[position]].member.initializer() else {
            return false;
        };
        let mut collector = ThisPropertyCollector::default();
        collector.visit_expression(initializer);
        if collector.names.is_empty() {
            return false;
        }

        members[from_position..position].iter().any(|&index| {
            if self.entries[index].member.initializer().is_none() {
                return false;
            }
            let other_name = self.name(index);
            collector.names.iter().any(|&name| name == other_name)
        })
    }

    fn check_required_order(
        &self,
        members: &[usize],
        switch_index: usize,
        optionality_order: OptionalityOrder,
    ) -> bool {
        let optional = |position: usize| self.is_optional(members[position]);
        let report = |position: usize| {
            let index = members[position];
            self.ctx.diagnostic(incorrect_required_members_order_diagnostic(
                self.entries[index].member.span(),
                &self.name(index),
                if optionality_order == OptionalityOrder::RequiredFirst {
                    "required"
                } else {
                    "optional"
                },
            ));
        };

        if optional(0) != (optionality_order == OptionalityOrder::OptionalFirst) {
            report(0);
            return false;
        }

        for i in switch_index + 1..members.len() {
            if optional(i) != optional(switch_index) {
                report(switch_index);
                return false;
            }
        }
        true
    }
}

/// Describes the lowest rank greater than `target` among the ranks seen so far.
fn lowest_rank_label(ranks: &[i32], target: i32, order: &MemberTypeList) -> String {
    let mut lowest = ranks[ranks.len() - 1];
    for &rank in ranks {
        if rank > target {
            lowest = lowest.min(rank);
        }
    }
    usize::try_from(lowest)
        .ok()
        .and_then(|index| order.entries.get(index))
        .map_or_default(MemberTypeEntry::label)
}

/// Collects `this.<name>` reads that run while a field initializer is evaluated.
#[derive(Default)]
struct ThisPropertyCollector<'a> {
    names: Vec<&'a str>,
}

impl<'a> VisitJs<'a> for ThisPropertyCollector<'a> {
    fn visit_function(&mut self, _it: &Function<'a>, _flags: oxc_semantic::ScopeFlags) {}

    fn visit_arrow_function_expression(&mut self, _it: &ArrowFunctionExpression<'a>) {}

    fn visit_class_body(&mut self, _it: &ClassBody<'a>) {}

    fn visit_static_member_expression(&mut self, it: &StaticMemberExpression<'a>) {
        if matches!(it.object, Expression::ThisExpression(_)) {
            self.names.push(it.property.name.as_str());
        }
        walk_js::walk_static_member_expression(self, it);
    }

    fn visit_private_field_expression(&mut self, it: &PrivateFieldExpression<'a>) {
        if matches!(it.object, Expression::ThisExpression(_)) {
            self.names.push(it.field.name.as_str());
        }
        walk_js::walk_private_field_expression(self, it);
    }

    fn visit_computed_member_expression(&mut self, it: &ComputedMemberExpression<'a>) {
        if matches!(it.object, Expression::ThisExpression(_)) {
            match &it.expression {
                Expression::StringLiteral(lit) => self.names.extend(lit.value.as_str()),
                Expression::TemplateLiteral(lit) => {
                    self.names.extend(lit.single_quasi().and_then(oxc_str::JSStr::as_str));
                }
                _ => {}
            }
        }
        walk_js::walk_computed_member_expression(self, it);
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        (r"class A { x = 1; constructor() {} m() {} }", None),
        (r"class A { public y = 2; protected z = 3; private x = 1; }", None),
        (r"class A { public static x = 1; public y = 2; }", None),
        (r"class A { private q = 2; #p = 1; }", None),
        (r"class A { x = 1; static { } constructor() {} }", None),
        (r"class A { get a() { return 1; } set a(v) {} m() {} }", None),
        (r"class A { x = 2; accessor a = 1; }", None),
        (r"class A { x = 1; f = () => 1; }", None),
        (r"class A { readonly x = 1; y = 2; }", None),
        (r"class A { @dec() x = 1; y = 2; }", None),
        (r"class A { [key: string]: number; x = 1; }", None),
        (r"class A { 'quoted' = 1; 1 = 2; [computed] = 3; }", None),
        (r"interface I { [k: string]: number; a: string; m(): void; }", None),
        (r"interface I { (): void; a: string; }", None),
        (r"interface I { a: string; new (): I; }", None),
        (r"interface I { readonly a: string; b: string; }", None),
        (r"type T = { a: string; m(): void };", None),
        (r"type T = { m(): void; a: string };", Some(serde_json::json!([{"default": "never"}]))),
        (
            r"interface I { a: string; b: string }",
            Some(serde_json::json!([{"interfaces": {"order": "alphabetically"}}])),
        ),
        (
            r"class A { m() {} x = 1; }",
            Some(serde_json::json!([{"default": {"memberTypes": ["method", "field"]}}])),
        ),
        (
            r"class A { public n() {} private m() {} }",
            Some(
                serde_json::json!([{"default": {"memberTypes": ["public-method", "private-method"]}}]),
            ),
        ),
        (
            r"class A { private m() {} public n() {} }",
            Some(
                serde_json::json!([{"default": {"memberTypes": ["private-method", "public-method"]}}]),
            ),
        ),
        (
            r"class A { b() {} a = 1; }",
            Some(serde_json::json!([{"default": {"memberTypes": [["field", "method"]]}}])),
        ),
        (
            r"class A { m2() {} static m() {} }",
            Some(
                serde_json::json!([{"default": {"memberTypes": ["instance-method", "static-method"]}}]),
            ),
        ),
        (
            r"class A { constructor() {} x = 1; }",
            Some(
                serde_json::json!([{"default": {"memberTypes": ["public-constructor", "field"]}}]),
            ),
        ),
        (
            r"class A { @dec() x = 1; y = 2; }",
            Some(serde_json::json!([{"default": {"memberTypes": ["decorated-field", "field"]}}])),
        ),
        (
            r"class A { readonly r = 1; f = 2; }",
            Some(serde_json::json!([{"default": {"memberTypes": ["readonly-field", "field"]}}])),
        ),
        (
            r"class A { f = 2; readonly r = 1; }",
            Some(serde_json::json!([{"default": {"memberTypes": ["field", "readonly-field"]}}])),
        ),
        (r"class A { m() {} x = 1; }", Some(serde_json::json!([{"classes": ["method", "field"]}]))),
        (
            r"class A { x = 1; m() {} }",
            Some(serde_json::json!([{"classExpressions": ["method", "field"]}])),
        ),
        (r"class A { x = 1; m() {} }", Some(serde_json::json!([{"classes": "never"}]))),
        (
            r"class A { m() {} x = 1; }",
            Some(
                serde_json::json!([{"default": {"memberTypes": "never", "order": "alphabetically"}}]),
            ),
        ),
        (
            r"class A { public static x = 1; public y = 2; }",
            Some(serde_json::json!([{"default": {"memberTypes": ["public-field"]}}])),
        ),
        (
            r"class A { x = 1; m() {} }",
            Some(serde_json::json!([{"default": {"memberTypes": ["method"]}}])),
        ),
        (
            r"class A { a = 1; b = 2; }",
            Some(serde_json::json!([{"default": {"order": "alphabetically"}}])),
        ),
        (
            r"class A { B = 1; a = 2; }",
            Some(serde_json::json!([{"default": {"order": "alphabetically"}}])),
        ),
        (
            r"class A { a = 1; B = 2; c = 3; }",
            Some(serde_json::json!([{"default": {"order": "alphabetically-case-insensitive"}}])),
        ),
        (
            r"class A { b = 1; a = this.b; }",
            Some(serde_json::json!([{"default": {"order": "alphabetically"}}])),
        ),
        (
            r"class A { b = 1; a = () => this.b; }",
            Some(serde_json::json!([{"default": {"order": "alphabetically"}}])),
        ),
        (
            r"class A { b = 1; a = this['b']; }",
            Some(serde_json::json!([{"default": {"order": "alphabetically"}}])),
        ),
        (
            r"class A { b = 1; a = foo(this.b); }",
            Some(serde_json::json!([{"default": {"order": "alphabetically"}}])),
        ),
        (
            r"class A { item2 = 1; item10 = 2; }",
            Some(serde_json::json!([{"default": {"order": "natural"}}])),
        ),
        (
            r"class A { Item2 = 1; item10 = 2; }",
            Some(serde_json::json!([{"default": {"order": "natural-case-insensitive"}}])),
        ),
        (
            r"class A { a = 1; a = 2; }",
            Some(serde_json::json!([{"default": {"order": "alphabetically"}}])),
        ),
        (
            r"class A { constructor() {} a() {} }",
            Some(serde_json::json!([{"default": {"order": "alphabetically"}}])),
        ),
        (
            r"interface I { a?: string; b: string; }",
            Some(serde_json::json!([{"interfaces": {"optionalityOrder": "optional-first"}}])),
        ),
        (
            r"interface I { a: string; b?: string; }",
            Some(serde_json::json!([{"interfaces": {"optionalityOrder": "required-first"}}])),
        ),
        (
            r"interface I { a: string; b: string; c?: string; d?: string }",
            Some(
                serde_json::json!([{"interfaces": {"optionalityOrder": "required-first", "order": "alphabetically"}}]),
            ),
        ),
        (
            r"class A { a: string; constructor() {} b?: string; }",
            Some(serde_json::json!([{"classes": {"optionalityOrder": "required-first"}}])),
        ),
        (
            r"class A { x = 1; }",
            Some(serde_json::json!([{"default": {"order": "alphabetically"}}])),
        ),
        (r"", Some(serde_json::json!([{"default": {"order": "alphabetically"}}]))),
        (
            r"class A { }",
            Some(serde_json::json!([{"classes": {"optionalityOrder": "required-first"}}])),
        ),
        (r"declare class A { m(): void; x: number; }", None),
        (r"class A { private constructor() {} public constructor(x: number); }", None),
        (r"class A { @dec() get a() { return 1; } m() {} }", None),
        (
            r"class A { readonly [key: string]: number; x = 1; }",
            Some(
                serde_json::json!([{"default": {"memberTypes": ["signature", "readonly-signature", "field"]}}]),
            ),
        ),
        (
            r"class A { x = 1; m() {} }",
            Some(serde_json::json!([{"default": {"memberTypes": ["field", ["method"]]}}])),
        ),
        (
            r"class A { x = 1; m() {} }",
            Some(serde_json::json!([{"default": {"memberTypes": [["field", "method"]]}}])),
        ),
        (
            r"class A { m() {} constructor() {} }",
            Some(serde_json::json!([{"default": {"memberTypes": [["constructor", "method"]]}}])),
        ),
        (
            r"class A { public abstract m(): void; }",
            Some(serde_json::json!([{"default": {"memberTypes": ["public-abstract-method"]}}])),
        ),
        (
            r"class A { @dec() m() {} n() {} }",
            Some(
                serde_json::json!([{"default": {"memberTypes": ["public-decorated-method", "method"]}}]),
            ),
        ),
        (
            r"class A { @dec() readonly r = 1; @dec() f = 2; }",
            Some(
                serde_json::json!([{"default": {"memberTypes": ["decorated-field", "readonly-field"]}}]),
            ),
        ),
    ];

    let fail = vec![
        (r"class A { m() {} constructor() {} }", None),
        (r"class A { m() {} x = 1; }", None),
        (r"class A { private x = 1; public y = 2; }", None),
        (r"class A { private m() {} protected n() {} public o() {} }", None),
        (r"class A { public y = 2; public static x = 1; }", None),
        (r"class A { #p = 1; private q = 2; }", None),
        (r"class A { static { } x = 1; }", None),
        (r"class A { m() {} get a() { return 1; } }", None),
        (r"class A { set a(v) {} get a() { return 1; } }", None),
        (r"class A { accessor a = 1; x = 2; }", None),
        (r"class A { f = () => 1; x = 1; }", None),
        (r"class A { m(): void; m(a?: number): void {} x = 1; }", None),
        (r"abstract class A { abstract m(): void; abstract x: number; }", None),
        (r"abstract class A { abstract x: number; abstract m(): void; public y = 1; }", None),
        (r"class A { m() {} readonly x = 1; }", None),
        (r"class A { @dec() m() {} x = 1; }", None),
        (r"class A { x = 1; [key: string]: number; }", None),
        (r"const A = class { m() {} x = 1; };", None),
        (r"class A { m() {} constructor() {} z = 1; }", None),
        (r"interface I { m(): void; a: string; }", None),
        (r"interface I { new (): I; a: string; (): void; }", None),
        (r"type T = { m(): void; a: string };", None),
        (
            r"interface I { m(): void; a: string }",
            Some(serde_json::json!([{"interfaces": ["field", "method"]}])),
        ),
        (
            r"interface I { a: string; m(): void }",
            Some(serde_json::json!([{"interfaces": ["method", "field"]}])),
        ),
        (
            r"interface I { b: string; a: string }",
            Some(serde_json::json!([{"interfaces": {"order": "alphabetically"}}])),
        ),
        (
            r"class A { x = 1; m() {} }",
            Some(serde_json::json!([{"default": {"memberTypes": ["method", "field"]}}])),
        ),
        (
            r"class A { private m() {} public n() {} }",
            Some(
                serde_json::json!([{"default": {"memberTypes": ["public-method", "private-method"]}}]),
            ),
        ),
        (
            r"class A { a() {} b = 1; c() {} }",
            Some(serde_json::json!([{"default": {"memberTypes": ["field", "method"]}}])),
        ),
        (
            r"class A { a = 1; b() {} c = 2; d() {} }",
            Some(serde_json::json!([{"default": {"memberTypes": ["field", "method"]}}])),
        ),
        (
            r"class A { static m() {} m2() {} }",
            Some(
                serde_json::json!([{"default": {"memberTypes": ["instance-method", "static-method"]}}]),
            ),
        ),
        (
            r"class A { x = 1; constructor() {} }",
            Some(
                serde_json::json!([{"default": {"memberTypes": ["public-constructor", "field"]}}]),
            ),
        ),
        (
            r"class A { y = 2; @dec() x = 1; }",
            Some(serde_json::json!([{"default": {"memberTypes": ["decorated-field", "field"]}}])),
        ),
        (
            r"class A { f = 2; readonly r = 1; }",
            Some(serde_json::json!([{"default": {"memberTypes": ["readonly-field", "field"]}}])),
        ),
        (r"class A { x = 1; m() {} }", Some(serde_json::json!([{"classes": ["method", "field"]}]))),
        (
            r"const A = class { x = 1; m() {} };",
            Some(serde_json::json!([{"classExpressions": ["method", "field"]}])),
        ),
        (
            r"class A { x = 1; m() {} }",
            Some(
                serde_json::json!([{"default": {"memberTypes": "never", "order": "alphabetically"}}]),
            ),
        ),
        (
            r"class A { static { } m() {} }",
            Some(
                serde_json::json!([{"default": {"memberTypes": ["method", "static-initialization"]}}]),
            ),
        ),
        (
            r"class A { b = 1; a = 2; }",
            Some(serde_json::json!([{"default": {"order": "alphabetically"}}])),
        ),
        (
            r"class A { a = 1; B = 2; }",
            Some(serde_json::json!([{"default": {"order": "alphabetically"}}])),
        ),
        (
            r"class A { b = 1; A = 2; }",
            Some(serde_json::json!([{"default": {"order": "alphabetically-case-insensitive"}}])),
        ),
        (
            r"class A { z = 1; m() {} b() {} }",
            Some(serde_json::json!([{"default": {"order": "alphabetically"}}])),
        ),
        (
            r"class A { m() {} z = 1; a = 1; }",
            Some(serde_json::json!([{"default": {"order": "alphabetically"}}])),
        ),
        (
            r"class A { a = 1; c = 2; b = 3; d = 4; }",
            Some(serde_json::json!([{"default": {"order": "alphabetically"}}])),
        ),
        (
            r"class A { c = 1; b = 2; a = 3; }",
            Some(serde_json::json!([{"default": {"order": "alphabetically"}}])),
        ),
        (
            r"class A { #b = 1; a = this.#b; }",
            Some(serde_json::json!([{"default": {"order": "alphabetically"}}])),
        ),
        (
            r"class A { b = 1; a = class { x = this.b; }; }",
            Some(serde_json::json!([{"default": {"order": "alphabetically"}}])),
        ),
        (
            r"class A { b() {} a() {} }",
            Some(serde_json::json!([{"default": {"order": "alphabetically"}}])),
        ),
        (
            r"class A { item10 = 1; item2 = 2; }",
            Some(serde_json::json!([{"default": {"order": "natural"}}])),
        ),
        (
            r"class A { item10 = 1; Item2 = 2; }",
            Some(serde_json::json!([{"default": {"order": "natural-case-insensitive"}}])),
        ),
        (
            r"class A { private b = 1; public a = 2; }",
            Some(serde_json::json!([{"default": {"order": "alphabetically"}}])),
        ),
        (
            r"class A { [k: string]: any; b = 1; a = 2; }",
            Some(serde_json::json!([{"default": {"order": "alphabetically"}}])),
        ),
        (
            r"class A { 'b' = 1; a = 2; }",
            Some(serde_json::json!([{"default": {"order": "alphabetically"}}])),
        ),
        (
            r"class A { [b] = 1; a = 2; }",
            Some(serde_json::json!([{"default": {"order": "alphabetically"}}])),
        ),
        (
            r"class A { a() {} constructor() {} }",
            Some(serde_json::json!([{"default": {"order": "alphabetically"}}])),
        ),
        (
            r"class A { m() {} constructor() {} z = 1; a = 2; }",
            Some(serde_json::json!([{"default": {"order": "alphabetically"}}])),
        ),
        (
            r"class A { static { } b = 1; a = 2; }",
            Some(serde_json::json!([{"default": {"order": "alphabetically"}}])),
        ),
        (
            r"interface I { a: string; b?: string; }",
            Some(serde_json::json!([{"interfaces": {"optionalityOrder": "optional-first"}}])),
        ),
        (
            r"interface I { a?: string; b: string; }",
            Some(serde_json::json!([{"interfaces": {"optionalityOrder": "required-first"}}])),
        ),
        (
            r"interface I { a?: string; b: string; c?: string; }",
            Some(serde_json::json!([{"interfaces": {"optionalityOrder": "required-first"}}])),
        ),
        (
            r"interface I { a: string; b?: string; c: string; }",
            Some(serde_json::json!([{"interfaces": {"optionalityOrder": "optional-first"}}])),
        ),
        (
            r"interface I { b: string; a: string; d?: string; c?: string }",
            Some(
                serde_json::json!([{"interfaces": {"optionalityOrder": "required-first", "order": "alphabetically"}}]),
            ),
        ),
        (
            r"interface I { b?: string; a?: string; }",
            Some(
                serde_json::json!([{"interfaces": {"optionalityOrder": "optional-first", "order": "alphabetically"}}]),
            ),
        ),
        (
            r"type T = { a?: string; b: string }",
            Some(serde_json::json!([{"typeLiterals": {"optionalityOrder": "required-first"}}])),
        ),
        (
            r"class A { a?: string; b: string; }",
            Some(serde_json::json!([{"classes": {"optionalityOrder": "required-first"}}])),
        ),
        (
            r"class A { m?(): void; x: string; }",
            Some(serde_json::json!([{"classes": {"optionalityOrder": "required-first"}}])),
        ),
        (
            r"interface I { m?(): void; a: string; }",
            Some(
                serde_json::json!([{"interfaces": {"memberTypes": ["field", "method"], "optionalityOrder": "required-first"}}]),
            ),
        ),
        (
            r"class A { b = 1; a = 2; m() {} z() {} y() {} }",
            Some(serde_json::json!([{"default": {"order": "alphabetically"}}])),
        ),
        (
            r"class A { m() {} b = 1; a = 2; c = 3; }",
            Some(serde_json::json!([{"default": {"order": "alphabetically"}}])),
        ),
        (
            r"class A { m() {} b = 1; a = 2; }",
            Some(serde_json::json!([{"default": {"order": "alphabetically"}}])),
        ),
        (
            r"class A { m() {} z = 1; a = 2; b = 3; }",
            Some(serde_json::json!([{"default": {"order": "alphabetically"}}])),
        ),
        (
            r"class A { m() {} z = 1; y = 2; x = 3; w = 4; }",
            Some(serde_json::json!([{"default": {"order": "alphabetically"}}])),
        ),
        (r"class A { m(): void; m(x?: number): void {} x = 1; }", None),
        (r"class A { constructor(private x: number) {} y = 1; }", None),
        (r"class A { protected abstract x: number; public abstract y: number; }", None),
        (r"abstract class A { protected abstract m(): void; public abstract n(): void; }", None),
        (r"abstract class A { abstract m(): void; static x = 1; }", None),
        (r"class A { public static m() {} public static x = 1; }", None),
        (r"class A { static #p = 1; static q = 2; }", None),
        (r"class A { private static x = 1; public static y = 2; }", None),
        (r"class A { x = 1; static y = 2; }", None),
        (r"class A { accessor a = 1; get b() { return 1; } constructor() {} }", None),
        (r"class A { m() {} @dec() get a() { return 1; } }", None),
        (r"class A { m() {} @dec() private x = 1; }", None),
        (
            r"class A { readonly [key: string]: number; [k2: number]: string; }",
            Some(
                serde_json::json!([{"default": {"memberTypes": ["signature", "readonly-signature"]}}]),
            ),
        ),
        (
            r"class A { public m() {} private x = 1; protected y = 2; }",
            Some(serde_json::json!([{"default": {"memberTypes": ["field", "method"]}}])),
        ),
        (
            r"class A { private y = 1; public x = 2; z = 3; }",
            Some(
                serde_json::json!([{"default": {"memberTypes": ["public-field", "private-field"]}}]),
            ),
        ),
        (
            r"class A { private y = 1; public x = 2; protected z = 3; }",
            Some(
                serde_json::json!([{"default": {"memberTypes": ["public-field", "private-field"]}}]),
            ),
        ),
        (
            r"class A { #y = 1; public x = 2; }",
            Some(
                serde_json::json!([{"default": {"memberTypes": ["public-field", "#private-field"]}}]),
            ),
        ),
        (
            r"class A { #y() {} public x() {} }",
            Some(
                serde_json::json!([{"default": {"memberTypes": ["public-method", "#private-method"]}}]),
            ),
        ),
        (
            r"class A { m() {} static { } x = 1; }",
            Some(
                serde_json::json!([{"default": {"memberTypes": ["field", "static-initialization", "method"]}}]),
            ),
        ),
        (
            r"class A { get a() { return 1; } x = 1; }",
            Some(serde_json::json!([{"default": {"memberTypes": ["field", "get"]}}])),
        ),
        (
            r"class A { set a(v) {} x = 1; }",
            Some(serde_json::json!([{"default": {"memberTypes": ["field", "set"]}}])),
        ),
        (
            r"class A { m() {} get a() { return 1; } }",
            Some(serde_json::json!([{"default": {"memberTypes": ["get", "method"]}}])),
        ),
        (
            r"class A { m() {} static get a() { return 1; } }",
            Some(serde_json::json!([{"default": {"memberTypes": ["static-get", "method"]}}])),
        ),
        (
            r"class A { @dec() accessor a = 1; x = 1; }",
            Some(
                serde_json::json!([{"default": {"memberTypes": ["field", "decorated-accessor"]}}]),
            ),
        ),
        (
            r"class A { @dec() m() {} n() {} }",
            Some(serde_json::json!([{"default": {"memberTypes": ["method", "decorated-method"]}}])),
        ),
        (
            r"class A { n() {} @dec() public m() {} }",
            Some(
                serde_json::json!([{"default": {"memberTypes": ["public-decorated-method", "method"]}}]),
            ),
        ),
        (
            r"class A { @dec() f = 2; @dec() readonly r = 1; }",
            Some(
                serde_json::json!([{"default": {"memberTypes": ["decorated-readonly-field", "decorated-field"]}}]),
            ),
        ),
    ];

    Tester::new(MemberOrdering::NAME, MemberOrdering::PLUGIN, pass, fail).test_and_snapshot();
}
