//! Property-name mangling.
//!
//! The flow has three steps:
//!
//! 1. Collect property names without changing the AST.
//! 2. Assign one output name to each selected property name.
//! 3. Rewrite each program once.
//!
//! Keeping these steps separate lets bundlers share one mapping across programs.

use oxc_allocator::{Allocator, CloneIn, ReplaceWith};
use oxc_ast::{ast::*, builder::AstBuilder};
use oxc_ast_visit::{Visit, VisitMut, walk, walk_mut};
use oxc_ecmascript::StringToNumber;
use oxc_mangler::base54;
use oxc_span::Span;
use oxc_str::{ArenaIdentHashMap, ArenaIdentHashSet, CompactStr, Ident, JSStr, Str, format_ident};
use oxc_syntax::{identifier::is_identifier_name, number::ToJsString};
use rustc_hash::{FxHashMap, FxHashSet};

/// A property-mangle cache. `Some(name)` pins the output name and `None` keeps the property.
///
/// Pinned output names are authoritative and may intentionally be shared by multiple input
/// names. Automatically generated names never share an output or collide with a cache key or
/// pinned output.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ManglePropertyCache(FxHashMap<CompactStr, Option<CompactStr>>);

impl ManglePropertyCache {
    /// Add a cache entry after validating that its target is safe in every rewritten position.
    ///
    /// # Errors
    ///
    /// Returns an error when `target` is not an `IdentifierName` or is a hard-reserved property
    /// name.
    pub fn insert(
        &mut self,
        original: CompactStr,
        target: Option<CompactStr>,
    ) -> Result<(), InvalidManglePropertyCacheTarget> {
        if let Some(target) = &target
            && !is_valid_property_mangle_cache_target(target)
        {
            return Err(InvalidManglePropertyCacheTarget { original, target: target.clone() });
        }
        self.0.insert(original, target);
        Ok(())
    }

    /// Return the pinned target or reservation for an original property name.
    pub fn get(&self, original: &str) -> Option<&Option<CompactStr>> {
        self.0.get(original)
    }

    /// Iterate over original property names and their pinned targets or reservations.
    pub fn iter(&self) -> impl Iterator<Item = (&CompactStr, &Option<CompactStr>)> {
        self.0.iter()
    }

    /// Return whether the cache contains no mappings or reservations.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    fn insert_generated(&mut self, original: CompactStr, target: Option<CompactStr>) {
        self.0.insert(original, target);
    }
}

impl IntoIterator for ManglePropertyCache {
    type Item = (CompactStr, Option<CompactStr>);
    type IntoIter = <FxHashMap<CompactStr, Option<CompactStr>> as IntoIterator>::IntoIter;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

/// An invalid property-mangle cache target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidManglePropertyCacheTarget {
    pub original: CompactStr,
    pub target: CompactStr,
}

impl std::fmt::Display for InvalidManglePropertyCacheTarget {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "invalid property-mangle cache target for '{}': '{}' must be an IdentifierName other than '__proto__', 'constructor', or 'prototype'",
            self.original, self.target
        )
    }
}

impl std::error::Error for InvalidManglePropertyCacheTarget {}

/// An allocator-backed, single-application mapping from original property names to their final
/// names.
///
/// Applying a mapping more than once is not generally idempotent: a cache target may also be
/// another cache key or source candidate. Each program must therefore be rewritten exactly once.
pub type PropertyMapping<'a> = ArenaIdentHashMap<'a, Ident<'a>>;

/// Options for opt-in property-name mangling.
#[derive(Debug, Clone)]
pub struct ManglePropertiesOptions {
    /// Property names must match this expression to be mangled.
    pub include: lazy_regex::Regex,
    /// Matching property names are excluded after `include` is evaluated.
    pub exclude: Option<lazy_regex::Regex>,
    /// Exact property names that must remain unchanged.
    pub reserved: FxHashSet<CompactStr>,
    /// Also mangle quoted property occurrences.
    pub mangle_quoted: bool,
    /// Generate readable property names instead of base54 names.
    pub debug: bool,
    /// Stable input mappings and explicit `false`-equivalent reservations.
    pub cache: ManglePropertyCache,
    /// Pick each name from a hash of the property, so a small change to the input renames few
    /// properties. Frequent properties still get the shortest names.
    pub stable: bool,
}

impl ManglePropertiesOptions {
    pub fn new(include: lazy_regex::Regex) -> Self {
        Self {
            include,
            exclude: None,
            reserved: FxHashSet::default(),
            mangle_quoted: false,
            debug: false,
            cache: ManglePropertyCache::default(),
            stable: false,
        }
    }

    /// Compile an `include` pattern using Rust's regex syntax.
    ///
    /// # Errors
    ///
    /// Returns the regex parser's message when `include` is invalid.
    pub fn from_pattern(include: &str) -> Result<Self, String> {
        lazy_regex::Regex::new(include).map(Self::new).map_err(|error| error.to_string())
    }
}

/// Returns whether a user-provided cache target can be emitted in every property position.
pub fn is_valid_property_mangle_cache_target(name: &str) -> bool {
    !is_hard_reserved(name) && is_identifier_name(name)
}

fn is_hard_reserved(name: &str) -> bool {
    matches!(name, "__proto__" | "constructor" | "prototype")
}

fn numeric_key_string(value: f64) -> String {
    if value == 0.0 { "0".to_string() } else { value.to_js_string() }
}

fn is_canonical_numeric_string(name: &str) -> bool {
    let value = name.string_to_number();
    if value.is_nan() {
        return name == "NaN";
    }
    numeric_key_string(value) == name
}

fn key_annotated_spans(program: &Program<'_>) -> FxHashSet<u32> {
    program
        .comments
        .iter()
        .filter(|comment| comment.is_property_key_annotation())
        .map(|comment| comment.attached_to)
        .collect()
}

/// Data gathered by the read-only collection phase.
#[derive(Debug)]
struct PropertyCollectState<'a> {
    /// Number of candidate occurrences before eligibility filtering.
    frequencies: ArenaIdentHashMap<'a, u32>,
    /// Spellings that remain in the output and therefore cannot be automatic output names.
    occupied: ArenaIdentHashSet<'a>,
}

impl<'a> PropertyCollectState<'a> {
    fn new_in(allocator: &'a Allocator) -> Self {
        Self {
            frequencies: ArenaIdentHashMap::new_in(allocator),
            occupied: ArenaIdentHashSet::new_in(allocator),
        }
    }
}

/// Property candidates and occupied names collected from one program.
///
/// This opaque value lets parallel callers collect with a shared options reference, then merge
/// the results into one [`PropertyMangler`] without cloning caches or reserved-name sets per
/// program.
#[derive(Debug)]
pub struct PropertyMangleCollection<'a>(&'a PropertyCollectState<'a>);

impl<'a> PropertyMangleCollection<'a> {
    /// Collect property candidates from one program without mutating its AST.
    ///
    /// The allocator must remain alive until the collection and any mangler it is merged into are
    /// dropped.
    pub fn from_program(
        options: &ManglePropertiesOptions,
        program: &Program<'a>,
        allocator: &'a Allocator,
    ) -> Self {
        let key_annotated = key_annotated_spans(program);
        Self(allocator.alloc(collect(options, program, &key_annotated, allocator)))
    }
}

/// A [`PropertyMangleCollection`] copied out of its allocator, so the program can be dropped.
#[derive(Debug, Default)]
pub struct OwnedPropertyMangleCollection {
    frequencies: Vec<(CompactStr, u32)>,
    occupied: Vec<CompactStr>,
}

impl PropertyMangleCollection<'_> {
    /// Copy the collected names so they outlive the program and its allocator.
    pub fn to_owned(&self) -> OwnedPropertyMangleCollection {
        OwnedPropertyMangleCollection {
            frequencies: self
                .0
                .frequencies
                .iter()
                .map(|(name, count)| (name.to_compact_str(), *count))
                .collect(),
            occupied: self.0.occupied.iter().map(|name| name.to_compact_str()).collect(),
        }
    }
}

struct PropertyCollector<'o, 'a> {
    options: &'o ManglePropertiesOptions,
    key_annotated: &'o FxHashSet<u32>,
    allocator: &'a Allocator,
    state: PropertyCollectState<'a>,
}

fn is_eligible(options: &ManglePropertiesOptions, name: &str) -> bool {
    if is_hard_reserved(name)
        || is_canonical_numeric_string(name)
        || options.reserved.contains(name)
        || !options.include.is_match(name)
        || options.exclude.as_ref().is_some_and(|regex| regex.is_match(name))
    {
        return false;
    }
    if let Some(cached) = options.cache.get(name) {
        return cached.is_some();
    }
    true
}

impl<'o, 'a> PropertyCollector<'o, 'a> {
    fn new(
        options: &'o ManglePropertiesOptions,
        key_annotated: &'o FxHashSet<u32>,
        allocator: &'a Allocator,
    ) -> Self {
        Self { options, key_annotated, allocator, state: PropertyCollectState::new_in(allocator) }
    }

    fn candidate(&mut self, name: Ident<'a>) {
        let count = self.state.frequencies.entry(name).or_default();
        *count = count.saturating_add(1);
    }

    fn quoted(&mut self, name: Ident<'a>) {
        if self.options.mangle_quoted {
            self.candidate(name);
        } else {
            self.occupy(name);
        }
    }

    fn occupy(&mut self, name: Ident<'a>) {
        self.state.occupied.insert(name);
    }

    fn special_literal(&self, span: Span) -> bool {
        self.key_annotated.contains(&span.start)
    }

    fn observe_literal(&mut self, span: Span, name: Ident<'a>) {
        if self.special_literal(span) {
            self.candidate(name);
        } else {
            // Compression can propagate or fold an arbitrary string into a property key after
            // property names have already been assigned. Keep every literal spelling out of the
            // generated namespace so that later materialization cannot merge distinct keys.
            self.occupy(name);
        }
    }

    fn classify_key_expression(&mut self, expression: &Expression<'a>) {
        match expression.get_inner_expression() {
            Expression::StringLiteral(literal) if self.special_literal(literal.span) => {}
            Expression::StringLiteral(literal) => {
                if let Some(name) = literal.value.as_str() {
                    self.quoted(Ident::from(name));
                }
            }
            Expression::TemplateLiteral(template)
                if template.expressions.is_empty() && self.special_literal(template.span) => {}
            Expression::TemplateLiteral(template) if template.expressions.is_empty() => {
                if let [quasi] = template.quasis.as_slice()
                    && let Some(cooked) = quasi.value.cooked.and_then(JSStr::as_str)
                {
                    self.quoted(Ident::from(cooked));
                }
            }
            Expression::ConditionalExpression(expression) => {
                self.classify_key_expression(&expression.consequent);
                self.classify_key_expression(&expression.alternate);
            }
            Expression::SequenceExpression(expression) => {
                if let Some(last) = expression.expressions.last() {
                    self.classify_key_expression(last);
                }
            }
            Expression::NumericLiteral(literal) => {
                let name = numeric_key_string(literal.value);
                self.occupy(Ident::from_str_in(&name, &self.allocator));
            }
            _ => {}
        }
    }

    fn classify_property_key(&mut self, key: &PropertyKey<'a>) {
        match key {
            PropertyKey::StaticIdentifier(identifier) => self.candidate(identifier.name),
            PropertyKey::PrivateIdentifier(_) | PropertyKey::StaticBigIntLiteral(_) => {}
            PropertyKey::StaticStringLiteral(literal) => {
                if !self.special_literal(literal.span)
                    && let Some(name) = literal.value.as_str()
                {
                    self.quoted(Ident::from(name));
                }
            }
            PropertyKey::StaticNumericLiteral(literal) | PropertyKey::NumericLiteral(literal) => {
                let name = numeric_key_string(literal.value);
                self.occupy(Ident::from_str_in(&name, &self.allocator));
            }
            key => {
                if let Some(expression) = key.as_expression() {
                    self.classify_key_expression(expression);
                }
            }
        }
    }
}

impl<'a> Visit<'a> for PropertyCollector<'_, 'a> {
    fn visit_directive(&mut self, directive: &Directive<'a>) {
        // Directives are not property-name positions.
        if let Some(name) = directive.expression.value.as_str() {
            self.occupy(Ident::from(name));
        }
    }

    fn visit_ts_type(&mut self, _ty: &TSType<'a>) {}

    fn visit_ts_property_signature(&mut self, _signature: &TSPropertySignature<'a>) {}

    fn visit_ts_method_signature(&mut self, _signature: &TSMethodSignature<'a>) {}

    fn visit_static_member_expression(&mut self, expression: &StaticMemberExpression<'a>) {
        self.candidate(expression.property.name);
        walk::walk_static_member_expression(self, expression);
    }

    fn visit_computed_member_expression(&mut self, expression: &ComputedMemberExpression<'a>) {
        self.classify_key_expression(&expression.expression);
        walk::walk_computed_member_expression(self, expression);
    }

    fn visit_property_key(&mut self, key: &PropertyKey<'a>) {
        self.classify_property_key(key);
        walk::walk_property_key(self, key);
    }

    fn visit_assignment_target_property_identifier(
        &mut self,
        property: &AssignmentTargetPropertyIdentifier<'a>,
    ) {
        self.candidate(property.binding.name);
        walk::walk_assignment_target_property_identifier(self, property);
    }

    fn visit_jsx_attribute_name(&mut self, name: &JSXAttributeName<'a>) {
        match name {
            JSXAttributeName::Identifier(identifier) => {
                self.candidate(Ident::from(identifier.name));
            }
            JSXAttributeName::NamespacedName(name) => {
                self.occupy(Ident::from(name.namespace.name));
                self.occupy(Ident::from(name.name.name));
            }
        }
        walk::walk_jsx_attribute_name(self, name);
    }

    fn visit_jsx_member_expression(&mut self, expression: &JSXMemberExpression<'a>) {
        self.candidate(Ident::from(expression.property.name));
        walk::walk_jsx_member_expression(self, expression);
    }

    fn visit_binary_expression(&mut self, expression: &BinaryExpression<'a>) {
        if expression.operator == BinaryOperator::In {
            self.classify_key_expression(&expression.left);
        }
        walk::walk_binary_expression(self, expression);
    }

    fn visit_string_literal(&mut self, literal: &StringLiteral<'a>) {
        if let Some(name) = literal.value.as_str() {
            self.observe_literal(literal.span, Ident::from(name));
        }
    }

    fn visit_template_literal(&mut self, template: &TemplateLiteral<'a>) {
        if template.expressions.is_empty()
            && let [quasi] = template.quasis.as_slice()
            && let Some(cooked) = quasi.value.cooked.and_then(JSStr::as_str)
        {
            self.observe_literal(template.span, Ident::from(cooked));
        }
        walk::walk_template_literal(self, template);
    }
}

fn collect<'a>(
    options: &ManglePropertiesOptions,
    program: &Program<'a>,
    key_annotated: &FxHashSet<u32>,
    allocator: &'a Allocator,
) -> PropertyCollectState<'a> {
    let mut collector = PropertyCollector::new(options, key_annotated, allocator);
    collector.visit_program(program);
    collector.state
}

/// Where each range of `base54` counters starts. A range is about four times the one before it,
/// and none crosses a counter at which names get one character longer: 54, 3510, 224,694 and
/// 14,380,470. Moving a start renames properties in every build that uses `stable`.
const RANGE_STARTS: [u32; 12] =
    [0, 54, 108, 324, 1188, 3510, 12_798, 49_950, 224_694, 923_670, 3_719_574, 14_380_470];
/// Hashed names to try in the one-letter range.
const FIRST_PROBES: u32 = 16;
/// Hashed names to try in every later range.
const PROBES: u32 = 4;

fn splitmix(mut x: u64) -> u64 {
    x ^= x >> 30;
    x = x.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

/// FNV-1a, then a finalizer. Written out so names stay the same across platforms and releases.
fn stable_hash(name: &str) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in name.bytes() {
        hash = (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
    }
    splitmix(hash)
}

/// Counts within a factor of two share a class, so most count changes keep a property's class.
fn frequency_class(count: u32) -> u32 {
    count.max(1).ilog2()
}

/// Every counter a name may take, in the order it tries them: a few picked by its hash in each
/// range, then every counter after the last range.
fn hashed_counters(name: &str) -> impl Iterator<Item = u32> + use<> {
    let hash = stable_hash(name);
    let hashed = RANGE_STARTS.windows(2).zip(1u64..).flat_map(move |(range, number)| {
        let (start, len) = (range[0], u64::from(range[1] - range[0]));
        let probes = if start == 0 { FIRST_PROBES } else { PROBES };
        let seed = hash.wrapping_add(number.wrapping_mul(0x9e37_79b9_7f4a_7c15));
        (0..probes).map(move |attempt| {
            #[expect(clippy::cast_possible_truncation)]
            let offset = (splitmix(seed.wrapping_add(u64::from(attempt))) % len) as u32;
            start + offset
        })
    });
    hashed.chain(RANGE_STARTS[RANGE_STARTS.len() - 1]..=u32::MAX)
}

fn debug_name<'a>(original: &str, attempt: u32, allocator: &'a Allocator) -> Ident<'a> {
    if is_identifier_name(original) {
        if attempt == 0 {
            format_ident!(allocator, "_${original}$_")
        } else {
            format_ident!(allocator, "_${original}${attempt}$_")
        }
    } else {
        format_ident!(allocator, "_$property{attempt}$_")
    }
}

fn assign<'a>(
    options: &ManglePropertiesOptions,
    state: &PropertyCollectState<'a>,
    allocator: &'a Allocator,
) -> (PropertyMapping<'a>, ManglePropertyCache) {
    // Eligibility depends only on the name, so evaluate it once after collection.
    let mut names: Vec<_> =
        state.frequencies.iter().filter(|(name, _)| is_eligible(options, name.as_str())).collect();
    // Debug names come from the original name, so they need no hashing to be stable.
    let stable = options.stable && !options.debug;
    if stable {
        names.sort_by_cached_key(|(name, count)| {
            (std::cmp::Reverse(frequency_class(**count)), stable_hash(name.as_str()), name.as_str())
        });
    } else {
        names.sort_unstable_by(|(name_a, count_a), (name_b, count_b)| {
            count_b.cmp(count_a).then_with(|| name_a.as_str().cmp(name_b.as_str()))
        });
    }

    // Generated names must avoid collected names, reservations, cache keys, and pinned targets.
    let mut occupied = ArenaIdentHashSet::from_iter_in(state.occupied.iter().copied(), allocator);
    occupied.extend(state.frequencies.keys().copied());
    occupied
        .extend(options.reserved.iter().map(|name| Ident::from_str_in(name.as_str(), &allocator)));
    occupied
        .extend(options.cache.0.keys().map(|name| Ident::from_str_in(name.as_str(), &allocator)));
    occupied.extend(
        options
            .cache
            .0
            .values()
            .flatten()
            .map(|name| Ident::from_str_in(name.as_str(), &allocator)),
    );

    let mut mapping = PropertyMapping::new_in(allocator);
    let mut cache = options.cache.clone();
    let mut counter = 0u32;

    for (original, _) in names {
        if let Some(Some(target)) = options.cache.get(original.as_str()) {
            mapping.insert(*original, Ident::from_str_in(target.as_str(), &allocator));
            continue;
        }

        let mut debug_attempt = 0u32;
        let mut hashed = stable.then(|| hashed_counters(original.as_str()));
        let target = loop {
            let candidate = if let Some(counters) = &mut hashed {
                let name = base54(counters.next().expect("property name space exhausted"));
                Ident::from_str_in(name.as_str(), &allocator)
            } else if options.debug {
                let candidate = debug_name(original.as_str(), debug_attempt, allocator);
                debug_attempt =
                    debug_attempt.checked_add(1).expect("debug property name space exhausted");
                candidate
            } else {
                let name = base54(counter);
                let candidate = Ident::from_str_in(name.as_str(), &allocator);
                counter = counter.checked_add(1).expect("property name space exhausted");
                candidate
            };
            if !occupied.contains(&candidate) && !is_hard_reserved(candidate.as_str()) {
                break candidate;
            }
        };
        occupied.insert(target);
        cache.insert_generated(original.to_compact_str(), Some(target.to_compact_str()));
        mapping.insert(*original, target);
    }

    (mapping, cache)
}

// Property keys can share syntax with local bindings. Expand shorthand when needed so only the
// property key changes.
struct PropertyRewriter<'a, 'm> {
    mapping: &'m PropertyMapping<'a>,
    mangle_quoted: bool,
    key_annotated: &'m FxHashSet<u32>,
    ast: AstBuilder<'a>,
}

impl<'a> PropertyRewriter<'a, '_> {
    fn special_literal(&self, span: Span) -> bool {
        self.key_annotated.contains(&span.start)
    }

    fn should_rewrite_literal(&self, span: Span) -> bool {
        self.key_annotated.contains(&span.start) || self.mangle_quoted
    }

    fn target(&self, original: Ident<'_>) -> Option<Ident<'a>> {
        self.mapping.get(&original).copied()
    }

    fn rename_string_literal(&self, literal: &mut StringLiteral<'a>) {
        if !self.should_rewrite_literal(literal.span) {
            return;
        }
        if let Some(name) = literal.value.as_str()
            && let Some(target) = self.target(Ident::from(name))
        {
            literal.value = Str::from(target).into();
            literal.raw = None;
        }
    }

    fn rename_template_literal(&self, template: &mut TemplateLiteral<'a>) {
        if !self.should_rewrite_literal(template.span) || !template.expressions.is_empty() {
            return;
        }
        if let [quasi] = template.quasis.as_mut_slice()
            && let Some(cooked) = quasi.value.cooked.and_then(JSStr::as_str)
            && let Some(target) = self.target(Ident::from(cooked))
        {
            let target = Str::from(target);
            quasi.value.cooked = Some(target.into());
            quasi.value.raw = target;
        }
    }

    fn rename_key_expression(&self, expression: &mut Expression<'a>) {
        match expression.get_inner_expression_mut() {
            // Annotated literals were already handled during traversal.
            Expression::StringLiteral(literal) if !self.special_literal(literal.span) => {
                self.rename_string_literal(literal);
            }
            Expression::TemplateLiteral(template) if !self.special_literal(template.span) => {
                self.rename_template_literal(template);
            }
            Expression::ConditionalExpression(expression) => {
                self.rename_key_expression(&mut expression.consequent);
                self.rename_key_expression(&mut expression.alternate);
            }
            Expression::SequenceExpression(expression) => {
                if let Some(last) = expression.expressions.last_mut() {
                    self.rename_key_expression(last);
                }
            }
            _ => {}
        }
    }

    fn direct_string_key(key: &PropertyKey<'a>) -> Option<(Str<'a>, Span)> {
        if let PropertyKey::StaticStringLiteral(literal) | PropertyKey::StringLiteral(literal) = key
        {
            literal.value.as_str().map(|name| (Str::from(name), literal.span))
        } else {
            None
        }
    }

    fn rewrite_key_position(
        &self,
        key: &mut PropertyKey<'a>,
        original_string: Option<(Str<'a>, Span)>,
    ) {
        if let Some((original, span)) = original_string
            && self.should_rewrite_literal(span)
            && let Some(target) = self.target(Ident::from(original))
        {
            *key = PropertyKey::StaticIdentifier(IdentifierName::boxed(span, target, &self.ast));
            return;
        }
        if let Some(expression) = key.as_expression_mut() {
            self.rename_key_expression(expression);
        }
    }

    fn rename_static_key(&self, key: &mut PropertyKey<'a>) {
        if let PropertyKey::StaticIdentifier(identifier) = key
            && let Some(target) = self.target(identifier.name)
        {
            identifier.name = target;
        }
    }

    // Inlining can hoist loads of the rewriter's fields into every expression visit.
    #[inline(never)]
    fn visit_computed_member(&mut self, expression: &mut Expression<'a>) {
        let Expression::ComputedMemberExpression(member) = expression else { unreachable!() };
        if let Expression::StringLiteral(literal) = &member.expression
            && self.should_rewrite_literal(literal.span)
            && let Some(original) = literal.value.as_str()
            && let Some(target) = self.target(Ident::from(original))
        {
            let property = IdentifierName::new(literal.span, target, &self.ast);
            expression.replace_with(|old| {
                let Expression::ComputedMemberExpression(member) = old else { unreachable!() };
                let member = member.unbox();
                Expression::StaticMemberExpression(StaticMemberExpression::boxed(
                    member.span,
                    member.object,
                    property,
                    member.optional,
                    &self.ast,
                ))
            });
            if let Expression::StaticMemberExpression(member) = expression {
                self.visit_expression(&mut member.object);
            }
        } else {
            self.visit_computed_member_expression(member);
        }
    }
}

impl<'a> VisitMut<'a> for PropertyRewriter<'a, '_> {
    // Codegen emits the directive's separate raw value, so leave directives unchanged.
    fn visit_directive(&mut self, _directive: &mut Directive<'a>) {}

    fn visit_ts_type(&mut self, _ty: &mut TSType<'a>) {}

    fn visit_ts_property_signature(&mut self, _signature: &mut TSPropertySignature<'a>) {}

    fn visit_ts_method_signature(&mut self, _signature: &mut TSMethodSignature<'a>) {}

    fn visit_static_member_expression(&mut self, expression: &mut StaticMemberExpression<'a>) {
        let original = expression.property.name;
        walk_mut::walk_static_member_expression(self, expression);
        if let Some(target) = self.target(original) {
            expression.property.name = target;
        }
    }

    fn visit_expression(&mut self, expression: &mut Expression<'a>) {
        if matches!(expression, Expression::ComputedMemberExpression(_)) {
            self.visit_computed_member(expression);
        } else {
            walk_mut::walk_expression(self, expression);
        }
    }

    fn visit_computed_member_expression(&mut self, expression: &mut ComputedMemberExpression<'a>) {
        walk_mut::walk_computed_member_expression(self, expression);
        self.rename_key_expression(&mut expression.expression);
    }

    fn visit_property_key(&mut self, key: &mut PropertyKey<'a>) {
        self.rename_static_key(key);
        walk_mut::walk_property_key(self, key);
    }

    fn visit_object_property(&mut self, property: &mut ObjectProperty<'a>) {
        let original_string = Self::direct_string_key(&property.key);
        let expands_shorthand = property.shorthand
            && matches!(&property.key, PropertyKey::StaticIdentifier(identifier) if self.target(identifier.name).is_some());
        walk_mut::walk_object_property(self, property);
        if expands_shorthand {
            property.shorthand = false;
        }
        self.rewrite_key_position(&mut property.key, original_string);
    }

    fn visit_object_method_property(&mut self, property: &mut ObjectMethodProperty<'a>) {
        let original_string = Self::direct_string_key(&property.key);
        walk_mut::walk_object_method_property(self, property);
        self.rewrite_key_position(&mut property.key, original_string);
    }

    fn visit_binding_property(&mut self, property: &mut BindingProperty<'a>) {
        let original_string = Self::direct_string_key(&property.key);
        let expands_shorthand = property.shorthand
            && matches!(&property.key, PropertyKey::StaticIdentifier(identifier) if self.target(identifier.name).is_some());
        walk_mut::walk_binding_property(self, property);
        if expands_shorthand {
            property.shorthand = false;
        }
        self.rewrite_key_position(&mut property.key, original_string);
    }

    fn visit_assignment_target_property(&mut self, property: &mut AssignmentTargetProperty<'a>) {
        if let AssignmentTargetProperty::AssignmentTargetPropertyIdentifier(identifier) = property {
            let original = identifier.binding.name;
            let target = self.target(original);
            walk_mut::walk_assignment_target_property(self, property);
            if let Some(target) = target
                && let AssignmentTargetProperty::AssignmentTargetPropertyIdentifier(identifier) =
                    property
            {
                let span = identifier.span;
                let binding_span = identifier.binding.span;
                let binding_name = identifier.binding.name;
                let reference_id = identifier.binding.reference_id.get();
                let init = identifier.init.take();
                let assignment_target = reference_id.map_or_else(
                    || {
                        AssignmentTarget::new_assignment_target_identifier(
                            binding_span,
                            binding_name,
                            &self.ast,
                        )
                    },
                    |reference_id| {
                        AssignmentTarget::new_assignment_target_identifier_with_reference_id(
                            binding_span,
                            binding_name,
                            reference_id,
                            &self.ast,
                        )
                    },
                );
                let binding = if let Some(init) = init {
                    AssignmentTargetMaybeDefault::new_assignment_target_with_default(
                        span,
                        assignment_target,
                        init,
                        &self.ast,
                    )
                } else {
                    match assignment_target {
                        AssignmentTarget::AssignmentTargetIdentifier(identifier) => {
                            AssignmentTargetMaybeDefault::AssignmentTargetIdentifier(identifier)
                        }
                        _ => unreachable!(),
                    }
                };
                let name = PropertyKey::StaticIdentifier(IdentifierName::boxed(
                    binding_span,
                    target,
                    &self.ast,
                ));
                *property = AssignmentTargetProperty::new_assignment_target_property_property(
                    span, name, binding, &self.ast,
                );
            }
            return;
        }
        walk_mut::walk_assignment_target_property(self, property);
    }

    fn visit_assignment_target_property_property(
        &mut self,
        property: &mut AssignmentTargetPropertyProperty<'a>,
    ) {
        let original_string = Self::direct_string_key(&property.name);
        walk_mut::walk_assignment_target_property_property(self, property);
        self.rewrite_key_position(&mut property.name, original_string);
    }

    fn visit_property_definition(&mut self, property: &mut PropertyDefinition<'a>) {
        let original_string = Self::direct_string_key(&property.key);
        walk_mut::walk_property_definition(self, property);
        self.rewrite_key_position(&mut property.key, original_string);
    }

    fn visit_accessor_property(&mut self, property: &mut AccessorProperty<'a>) {
        let original_string = Self::direct_string_key(&property.key);
        walk_mut::walk_accessor_property(self, property);
        self.rewrite_key_position(&mut property.key, original_string);
    }

    fn visit_method_definition(&mut self, method: &mut MethodDefinition<'a>) {
        let original_string = Self::direct_string_key(&method.key);
        walk_mut::walk_method_definition(self, method);
        self.rewrite_key_position(&mut method.key, original_string);
    }

    fn visit_binary_expression(&mut self, expression: &mut BinaryExpression<'a>) {
        walk_mut::walk_binary_expression(self, expression);
        if expression.operator == BinaryOperator::In {
            self.rename_key_expression(&mut expression.left);
        }
    }

    fn visit_jsx_attribute_name(&mut self, name: &mut JSXAttributeName<'a>) {
        if let JSXAttributeName::Identifier(identifier) = name {
            let original = identifier.name;
            walk_mut::walk_jsx_attribute_name(self, name);
            if let JSXAttributeName::Identifier(identifier) = name
                && let Some(target) = self.target(Ident::from(original))
            {
                identifier.name = Str::from(target);
            }
        } else {
            walk_mut::walk_jsx_attribute_name(self, name);
        }
    }

    fn visit_jsx_member_expression(&mut self, expression: &mut JSXMemberExpression<'a>) {
        let original = expression.property.name;
        walk_mut::walk_jsx_member_expression(self, expression);
        if let Some(target) = self.target(Ident::from(original)) {
            expression.property.name = Str::from(target);
        }
    }

    fn visit_string_literal(&mut self, literal: &mut StringLiteral<'a>) {
        if self.key_annotated.contains(&literal.span.start) {
            self.rename_string_literal(literal);
        }
    }

    fn visit_template_literal(&mut self, template: &mut TemplateLiteral<'a>) {
        if self.key_annotated.contains(&template.span.start) {
            self.rename_template_literal(template);
        }
        walk_mut::walk_template_literal(self, template);
    }
}

/// Three-phase property-name mangler.
pub struct PropertyMangler<'a> {
    allocator: &'a Allocator,
    options: ManglePropertiesOptions,
    state: PropertyCollectState<'a>,
    mapping: PropertyMapping<'a>,
    cache: ManglePropertyCache,
}

impl<'a> PropertyMangler<'a> {
    pub fn new_in(options: ManglePropertiesOptions, allocator: &'a Allocator) -> Self {
        Self {
            allocator,
            cache: ManglePropertyCache::default(),
            options,
            state: PropertyCollectState::new_in(allocator),
            mapping: PropertyMapping::new_in(allocator),
        }
    }

    /// Collect property occurrences and occupied spellings without mutating the AST.
    pub fn collect(&mut self, program: &Program<'a>) {
        let collection =
            PropertyMangleCollection::from_program(&self.options, program, self.allocator);
        self.merge_collected(&collection);
    }

    /// Merge candidates collected independently with equivalent options.
    ///
    /// This allows callers to collect programs in parallel, merge the results, and assign one
    /// mapping.
    pub fn merge_collected(&mut self, collection: &PropertyMangleCollection<'a>) {
        for (&name, &frequency) in &collection.0.frequencies {
            let total = self.state.frequencies.entry(name).or_default();
            *total = total.saturating_add(frequency);
        }
        self.state.occupied.extend(collection.0.occupied.iter().copied());
    }

    /// Merge candidates from a program that no longer exists.
    pub fn merge_owned(&mut self, collection: &OwnedPropertyMangleCollection) {
        for (name, frequency) in &collection.frequencies {
            let name = Ident::from_str_in(name.as_str(), &self.allocator);
            let total = self.state.frequencies.entry(name).or_default();
            *total = total.saturating_add(*frequency);
        }
        for name in &collection.occupied {
            self.state.occupied.insert(Ident::from_str_in(name.as_str(), &self.allocator));
        }
    }

    /// Assign deterministic names by descending occurrence frequency and lexical tie-break.
    pub fn assign(&mut self) -> &PropertyMapping<'a> {
        let (mapping, cache) = assign(&self.options, &self.state, self.allocator);
        self.mapping = mapping;
        self.cache = cache;
        &self.mapping
    }

    /// Rewrite every selected occurrence once.
    ///
    /// Do not apply this mapping to already-rewritten code. Cache targets are allowed to equal
    /// other cache keys, so a second application can incorrectly follow a mapping chain.
    pub fn rewrite(&self, program: &mut Program<'a>) {
        rewrite(&self.mapping, self.options.mangle_quoted, program, self.allocator);
    }

    /// Copy the assigned mapping into `allocator` so it no longer borrows the collected programs.
    pub fn shared_mapping_in<'b>(&self, allocator: &'b Allocator) -> SharedPropertyMapping<'b> {
        let names = self
            .mapping
            .iter()
            .map(|(original, target)| (original.clone_in(allocator), target.clone_in(allocator)));
        SharedPropertyMapping {
            mapping: PropertyMapping::from_iter_in(names, allocator),
            mangle_quoted: self.options.mangle_quoted,
        }
    }

    pub fn mapping(&self) -> &PropertyMapping<'a> {
        &self.mapping
    }

    pub fn cache(&self) -> &ManglePropertyCache {
        &self.cache
    }

    pub fn into_cache(self) -> ManglePropertyCache {
        self.cache
    }
}

/// An assigned mapping that can rewrite programs in other allocators, from any thread.
#[derive(Debug)]
pub struct SharedPropertyMapping<'a> {
    mapping: PropertyMapping<'a>,
    mangle_quoted: bool,
}

impl SharedPropertyMapping<'_> {
    /// Rewrite every selected occurrence once, allocating new nodes in the program's allocator.
    pub fn rewrite<'a>(&self, program: &mut Program<'a>, allocator: &'a Allocator) {
        rewrite(&self.mapping, self.mangle_quoted, program, allocator);
    }
}

fn rewrite<'a>(
    mapping: &PropertyMapping<'_>,
    mangle_quoted: bool,
    program: &mut Program<'a>,
    allocator: &'a Allocator,
) {
    if mapping.is_empty() {
        return;
    }
    let key_annotated = key_annotated_spans(program);
    let mut rewriter = PropertyRewriter {
        mapping,
        mangle_quoted,
        key_annotated: &key_annotated,
        ast: AstBuilder::from_program(allocator, program),
    };
    rewriter.visit_program(program);
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxc_str::static_ident;

    fn options(pattern: &str) -> ManglePropertiesOptions {
        ManglePropertiesOptions::new(lazy_regex::Regex::new(pattern).unwrap())
    }

    #[test]
    fn collection_is_send() {
        fn assert_send<T: Send>() {}
        assert_send::<PropertyMangleCollection<'static>>();
    }

    #[test]
    fn assignment_prefers_frequency_then_name() {
        let allocator = Allocator::default();
        let options = options("^_");
        let mut state = PropertyCollectState::new_in(&allocator);
        state.frequencies.extend([
            (static_ident!("_rare"), 1),
            (static_ident!("_often"), 3),
            (static_ident!("_also_often"), 3),
        ]);
        let (mapping, _) = assign(&options, &state, &allocator);
        assert_eq!(mapping["_also_often"].as_str(), "e");
        assert_eq!(mapping["_often"].as_str(), "t");
        assert_eq!(mapping["_rare"].as_str(), "n");
    }

    fn stable_state(
        allocator: &Allocator,
        names: impl Iterator<Item = (String, u32)>,
    ) -> PropertyCollectState<'_> {
        let mut state = PropertyCollectState::new_in(allocator);
        for (name, count) in names {
            state.frequencies.insert(Ident::from_str_in(&name, &allocator), count);
        }
        state
    }

    fn many_names() -> impl DoubleEndedIterator<Item = (String, u32)> {
        (0..5000u32).map(|i| (format!("_name{i}"), 1 + 2000 / (i + 1)))
    }

    #[test]
    fn stable_assignment_is_unique_and_avoids_occupied_names() {
        let allocator = Allocator::default();
        let mut options = options("^_");
        options.stable = true;
        let mut state = stable_state(&allocator, many_names());
        let occupied = ["e", "t", "n", "ee", "tn", "abc"];
        state.occupied.extend(occupied.iter().map(|name| Ident::from_str_in(name, &&allocator)));
        let (mapping, cache) = assign(&options, &state, &allocator);
        let targets: FxHashSet<&str> = mapping.values().map(Ident::as_str).collect();
        assert_eq!(mapping.len(), 5000);
        assert_eq!(targets.len(), 5000);
        assert_eq!(cache.iter().count(), 5000);
        assert!(occupied.iter().all(|name| !targets.contains(name)));
        assert!(targets.iter().all(|name| !name.starts_with("_name") && name.len() <= 3));
        // The most used names get the one-letter names.
        assert_eq!(mapping["_name0"].len(), 1);
        assert!(mapping.values().filter(|name| name.len() == 1).count() > 40);
    }

    #[test]
    fn stable_assignment_does_not_depend_on_collection_order() {
        let allocator = Allocator::default();
        let mut options = options("^_");
        options.stable = true;
        let forward = stable_state(&allocator, many_names());
        let backward = stable_state(&allocator, many_names().rev());
        let (first, _) = assign(&options, &forward, &allocator);
        let (second, _) = assign(&options, &backward, &allocator);
        assert!(first.iter().all(|(name, target)| second[name.as_str()] == *target));
    }

    #[test]
    fn stable_assignment_keeps_most_names_when_the_input_changes() {
        let allocator = Allocator::default();
        let mut options = options("^_");
        options.stable = true;
        let before = stable_state(&allocator, many_names());
        // One new name, and one more use of an existing name.
        let edited = many_names()
            .map(|(name, count)| if name == "_name700" { (name, count + 1) } else { (name, count) })
            .chain(std::iter::once(("_added".to_string(), 3)));
        let after = stable_state(&allocator, edited);
        let (first, _) = assign(&options, &before, &allocator);
        let (second, _) = assign(&options, &after, &allocator);
        let renamed =
            first.iter().filter(|(name, target)| second[name.as_str()] != **target).count();
        // Ranked assignment renames more than a thousand of these.
        assert!(renamed <= 20, "{renamed}");
    }

    #[test]
    fn stable_assignment_honors_pinned_names() {
        let allocator = Allocator::default();
        let mut options = options("^_");
        options.stable = true;
        options.cache.insert("_name3".into(), Some("pinned".into())).unwrap();
        options.cache.insert("_name4".into(), None).unwrap();
        let state = stable_state(&allocator, many_names());
        let (mapping, _) = assign(&options, &state, &allocator);
        assert_eq!(mapping["_name3"].as_str(), "pinned");
        assert!(!mapping.contains_key("_name4"));
    }

    #[test]
    fn stable_assignment_matches_known_names() {
        let allocator = Allocator::default();
        let mut options = options("^_");
        options.stable = true;
        let state = stable_state(&allocator, many_names());
        let (mapping, _) = assign(&options, &state, &allocator);
        let names = ["_name0", "_name1", "_name60", "_name700", "_name4999"];
        let targets: Vec<&str> = names.iter().map(|name| mapping[*name].as_str()).collect();
        assert_eq!(targets, ["H", "_", "r", "Gc", "gYe"]);
    }

    #[test]
    fn no_range_crosses_a_change_in_name_length() {
        assert!(RANGE_STARTS.is_sorted());
        for length in 1..=4 {
            let longer = |counter: &u32| base54(*counter).len() > length;
            let first_longer = RANGE_STARTS.iter().find(|counter| longer(counter)).unwrap();
            assert_eq!(base54(first_longer - 1).len(), length);
        }
    }

    #[test]
    fn assignment_honors_cache_and_allows_duplicate_targets() {
        let allocator = Allocator::default();
        let mut options = options("^_");
        options.cache.insert("_a".into(), Some("A".into())).unwrap();
        options.cache.insert("_b".into(), Some("A".into())).unwrap();
        options.cache.insert("_keep".into(), None).unwrap();
        let mut state = PropertyCollectState::new_in(&allocator);
        state.frequencies.extend([
            (static_ident!("_a"), 1),
            (static_ident!("_b"), 1),
            (static_ident!("_auto"), 1),
        ]);
        state.occupied.insert(static_ident!("_keep"));
        let (mapping, cache) = assign(&options, &state, &allocator);
        assert_eq!(mapping["_a"].as_str(), "A");
        assert_eq!(mapping["_b"].as_str(), "A");
        assert_ne!(mapping["_auto"].as_str(), "A");
        assert_eq!(cache.get("_keep"), Some(&None));

        let parsed = oxc_parser::Source::from_str(
            "obj._a; obj._b; obj._a; obj._auto; obj._keep;",
            oxc_span::SourceType::mjs(),
            &allocator,
        )
        .parse();
        assert!(parsed.diagnostics.is_empty());
        let mut program = parsed.program;
        options.cache = cache;
        let mut mangler = PropertyMangler::new_in(options, &allocator);
        mangler.collect(&program);
        mangler.assign();
        let before = allocator.used_bytes();
        mangler.rewrite(&mut program);
        assert_eq!(allocator.used_bytes(), before);
        drop(mangler);
        let code = oxc_codegen::Codegen::new()
            .with_options(oxc_codegen::CodegenOptions::minify())
            .build(&program)
            .code;
        assert_eq!(code, "obj.A;obj.A;obj.A;obj.e;obj._keep;");
    }

    #[test]
    fn assignment_filters_ineligible_collected_names() {
        let allocator = Allocator::default();
        let mut options = options("^(?:_|1$|constructor$)");
        options.exclude = Some(lazy_regex::Regex::new("^_excluded(?:One|Two)$").unwrap());
        options.reserved.insert("_reserved".into());
        options.cache.insert("_cached".into(), None).unwrap();
        let mut state = PropertyCollectState::new_in(&allocator);
        state.frequencies.extend([
            (static_ident!("_mangle"), 1),
            (static_ident!("_excludedOne"), 10),
            (static_ident!("_reserved"), 10),
            (static_ident!("_cached"), 10),
            (static_ident!("public"), 10),
            (static_ident!("1"), 10),
            (static_ident!("constructor"), 10),
        ]);
        let (mapping, cache) = assign(&options, &state, &allocator);
        assert_eq!(mapping.len(), 1);
        assert!(mapping.contains_key("_mangle"));
        assert_eq!(cache.get("_cached"), Some(&None));
    }

    #[test]
    fn hard_reservations_are_exact() {
        assert!(is_hard_reserved("__proto__"));
        assert!(is_hard_reserved("constructor"));
        assert!(is_hard_reserved("prototype"));
        assert!(!is_hard_reserved("toString"));
        assert!(!is_hard_reserved("then"));
    }

    #[test]
    fn cache_targets_are_identifier_names() {
        assert!(is_valid_property_mangle_cache_target("valid$name"));
        assert!(!is_valid_property_mangle_cache_target("not-valid"));
        assert!(!is_valid_property_mangle_cache_target("__proto__"));
        assert!(!is_valid_property_mangle_cache_target("constructor"));
        assert!(!is_valid_property_mangle_cache_target("prototype"));
    }

    #[test]
    fn invalid_cache_targets_cannot_enter_the_rust_engine() {
        let mut cache = ManglePropertyCache::default();
        for target in ["a-b", "__proto__", "constructor", "prototype", ""] {
            let error = cache.insert("_field".into(), Some(target.into())).unwrap_err();
            assert_eq!(error.original.as_str(), "_field");
            assert_eq!(error.target.as_str(), target);
            assert!(cache.is_empty());
        }
        cache.insert("_field".into(), Some("valid$name".into())).unwrap();
        assert_eq!(cache.get("_field").and_then(Option::as_deref), Some("valid$name"));
    }
}
