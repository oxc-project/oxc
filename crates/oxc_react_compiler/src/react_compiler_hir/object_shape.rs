// Copyright (c) Meta Platforms, Inc. and affiliates.
//
// This source code is licensed under the MIT license found in the
// LICENSE file in the root directory of this source tree.

//! Object shapes and function signatures, ported from ObjectShape.ts.
//!
//! Defines the shape registry used by Environment to resolve property types
//! and function call signatures for built-in objects, hooks, and user-defined types.

use std::borrow::Cow;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result as FmtResult;
use std::sync::Arc;

use oxc_allocator::Allocator;
use oxc_str::{Ident, IdentHashMap, format_ident, static_ident};

use crate::react_compiler_hir::Effect;
use crate::react_compiler_hir::Type;
use crate::react_compiler_hir::type_config::{
    AliasingEffectConfig, AliasingSignatureConfig, ValueKind, ValueReason,
};

// =============================================================================
// Shape ID constants (matching TS ObjectShape.ts)
// =============================================================================

pub const BUILT_IN_PROPS_ID: Ident<'static> = static_ident!("BuiltInProps");
pub const BUILT_IN_ARRAY_ID: Ident<'static> = static_ident!("BuiltInArray");
pub const BUILT_IN_SET_ID: Ident<'static> = static_ident!("BuiltInSet");
pub const BUILT_IN_MAP_ID: Ident<'static> = static_ident!("BuiltInMap");
pub const BUILT_IN_WEAK_SET_ID: Ident<'static> = static_ident!("BuiltInWeakSet");
pub const BUILT_IN_WEAK_MAP_ID: Ident<'static> = static_ident!("BuiltInWeakMap");
pub const BUILT_IN_FUNCTION_ID: Ident<'static> = static_ident!("BuiltInFunction");
pub const BUILT_IN_JSX_ID: Ident<'static> = static_ident!("BuiltInJsx");
pub const BUILT_IN_OBJECT_ID: Ident<'static> = static_ident!("BuiltInObject");
pub const BUILT_IN_USE_STATE_ID: Ident<'static> = static_ident!("BuiltInUseState");
pub const BUILT_IN_SET_STATE_ID: Ident<'static> = static_ident!("BuiltInSetState");
pub const BUILT_IN_USE_ACTION_STATE_ID: Ident<'static> = static_ident!("BuiltInUseActionState");
pub const BUILT_IN_SET_ACTION_STATE_ID: Ident<'static> = static_ident!("BuiltInSetActionState");
pub const BUILT_IN_USE_REF_ID: Ident<'static> = static_ident!("BuiltInUseRefId");
pub const BUILT_IN_REF_VALUE_ID: Ident<'static> = static_ident!("BuiltInRefValue");
pub const BUILT_IN_MIXED_READONLY_ID: Ident<'static> = static_ident!("BuiltInMixedReadonly");
pub const BUILT_IN_USE_EFFECT_HOOK_ID: Ident<'static> = static_ident!("BuiltInUseEffectHook");
pub const BUILT_IN_USE_LAYOUT_EFFECT_HOOK_ID: Ident<'static> =
    static_ident!("BuiltInUseLayoutEffectHook");
pub const BUILT_IN_USE_INSERTION_EFFECT_HOOK_ID: Ident<'static> =
    static_ident!("BuiltInUseInsertionEffectHook");
pub const BUILT_IN_USE_OPERATOR_ID: Ident<'static> = static_ident!("BuiltInUseOperator");
pub const BUILT_IN_USE_REDUCER_ID: Ident<'static> = static_ident!("BuiltInUseReducer");
pub const BUILT_IN_DISPATCH_ID: Ident<'static> = static_ident!("BuiltInDispatch");
pub const BUILT_IN_USE_CONTEXT_HOOK_ID: Ident<'static> = static_ident!("BuiltInUseContextHook");
pub const BUILT_IN_USE_TRANSITION_ID: Ident<'static> = static_ident!("BuiltInUseTransition");
pub const BUILT_IN_USE_OPTIMISTIC_ID: Ident<'static> = static_ident!("BuiltInUseOptimistic");
pub const BUILT_IN_SET_OPTIMISTIC_ID: Ident<'static> = static_ident!("BuiltInSetOptimistic");
pub const BUILT_IN_START_TRANSITION_ID: Ident<'static> = static_ident!("BuiltInStartTransition");
pub const BUILT_IN_USE_EFFECT_EVENT_ID: Ident<'static> = static_ident!("BuiltInUseEffectEvent");
pub const BUILT_IN_EFFECT_EVENT_ID: Ident<'static> = static_ident!("BuiltInEffectEventFunction");
pub const REANIMATED_SHARED_VALUE_ID: Ident<'static> = static_ident!("ReanimatedSharedValueId");

// =============================================================================
// Core types
// =============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HookKind {
    UseContext,
    UseState,
    UseActionState,
    UseReducer,
    UseRef,
    UseEffect,
    UseLayoutEffect,
    UseInsertionEffect,
    UseMemo,
    UseCallback,
    UseTransition,
    UseImperativeHandle,
    UseEffectEvent,
    UseOptimistic,
    Custom,
}

impl Display for HookKind {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            HookKind::UseContext => write!(f, "useContext"),
            HookKind::UseState => write!(f, "useState"),
            HookKind::UseActionState => write!(f, "useActionState"),
            HookKind::UseReducer => write!(f, "useReducer"),
            HookKind::UseRef => write!(f, "useRef"),
            HookKind::UseEffect => write!(f, "useEffect"),
            HookKind::UseLayoutEffect => write!(f, "useLayoutEffect"),
            HookKind::UseInsertionEffect => write!(f, "useInsertionEffect"),
            HookKind::UseMemo => write!(f, "useMemo"),
            HookKind::UseCallback => write!(f, "useCallback"),
            HookKind::UseTransition => write!(f, "useTransition"),
            HookKind::UseImperativeHandle => write!(f, "useImperativeHandle"),
            HookKind::UseEffectEvent => write!(f, "useEffectEvent"),
            HookKind::UseOptimistic => write!(f, "useOptimistic"),
            HookKind::Custom => write!(f, "Custom"),
        }
    }
}

/// Call signature of a function, used for type and effect inference.
/// Ported from TS `FunctionSignature`.
#[derive(Debug, Clone)]
pub struct FunctionSignature {
    pub positional_params: Vec<Effect>,
    pub rest_param: Option<Effect>,
    pub return_value_kind: ValueKind,
    pub return_value_reason: Option<ValueReason>,
    pub callee_effect: Effect,
    pub hook_kind: Option<HookKind>,
    pub no_alias: bool,
    pub mutable_only_if_operands_are_mutable: bool,
    pub impure: bool,
    /// When true, `impure` only applies if the call/construct has no arguments.
    /// Example: `new Date()` reads the clock and is impure, `new Date(timestamp)` is not.
    pub impure_if_no_args: bool,
    pub known_incompatible: Option<Cow<'static, str>>,
    pub canonical_name: Option<Cow<'static, str>>,
    /// Aliasing signature in config form. Full parsing into AliasingSignature
    /// with Place values is deferred until the aliasing effects system is ported.
    pub aliasing: Option<AliasingSignatureConfig>,
}

/// Shape of an object or function type.
/// Ported from TS `ObjectShape`.
#[derive(Debug, Clone)]
pub struct ObjectShape<'a> {
    pub properties: IdentHashMap<'a, Type<'a>>,
    pub function_type: Option<FunctionSignature>,
}

/// Layer-disjoint prefix for locally minted anonymous shape IDs so each registry
/// layer can use a fast non-atomic local `u32` counter without cross-layer collisions
/// or global `AtomicU32` cache-line contention.
#[derive(Debug, Clone, Copy)]
enum AnonPrefix {
    Base,
    Template,
    Local,
}

impl AnonPrefix {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Base => "base",
            Self::Template => "tpl",
            Self::Local => "local",
        }
    }
}

/// Registry mapping shape IDs to their ObjectShape definitions.
///
/// Supports three layers:
/// - **Static base** (`base`): process-wide `LazyLock` built-in shapes (`<base_N>`).
/// - **Template overlay** (`template_base`): optional per-config shared shapes (`<tpl_N>`).
/// - **Local overlay** (`entries`): per-function dynamic shapes (`<local_N>`).
pub struct ShapeRegistry<'a> {
    base: Option<&'static IdentHashMap<'static, ObjectShape<'static>>>,
    template_base: Option<Arc<IdentHashMap<'a, ObjectShape<'a>>>>,
    entries: IdentHashMap<'a, ObjectShape<'a>>,
    allocator: Option<&'a Allocator>,
    next_anon_counter: u32,
    anon_prefix: AnonPrefix,
}

impl<'a> ShapeRegistry<'a> {
    /// Create an empty builder-mode registry for the static base tables.
    pub fn new() -> Self {
        Self {
            base: None,
            template_base: None,
            entries: IdentHashMap::default(),
            allocator: None,
            next_anon_counter: 0,
            anon_prefix: AnonPrefix::Base,
        }
    }

    /// Create an overlay-mode registry for building a shared [`CompiledEnvironmentTemplate`].
    pub(crate) fn for_template(
        base: &'static IdentHashMap<'static, ObjectShape<'static>>,
        allocator: &'a Allocator,
    ) -> Self {
        Self {
            base: Some(base),
            template_base: None,
            entries: IdentHashMap::default(),
            allocator: Some(allocator),
            next_anon_counter: 0,
            anon_prefix: AnonPrefix::Template,
        }
    }

    /// Create an overlay-mode registry backed by both a static base and a shared template overlay.
    pub(crate) fn with_base_and_template(
        base: &'static IdentHashMap<'static, ObjectShape<'static>>,
        template_base: Option<Arc<IdentHashMap<'a, ObjectShape<'a>>>>,
        allocator: &'a Allocator,
    ) -> Self {
        Self {
            base: Some(base),
            template_base: template_base.filter(|m| !m.is_empty()),
            entries: IdentHashMap::default(),
            allocator: Some(allocator),
            next_anon_counter: 0,
            anon_prefix: AnonPrefix::Local,
        }
    }

    #[inline]
    pub fn get(&self, key: &str) -> Option<&ObjectShape<'a>> {
        if !self.entries.is_empty()
            && let Some(shape) = self.entries.get(key)
        {
            return Some(shape);
        }
        if let Some(tpl) = &self.template_base
            && let Some(shape) = tpl.get(key)
        {
            return Some(shape);
        }
        self.base.and_then(|b| b.get(key))
    }

    pub fn insert(&mut self, key: Ident<'a>, value: ObjectShape<'a>) {
        self.entries.insert(key, value);
    }

    /// Consume the registry and return the local entries map.
    pub(crate) fn into_entries(self) -> IdentHashMap<'a, ObjectShape<'a>> {
        self.entries
    }

    /// Consume the registry and return the inner map.
    /// Only valid in builder mode (no base).
    pub(crate) fn into_inner(self) -> IdentHashMap<'a, ObjectShape<'a>> {
        debug_assert!(self.base.is_none(), "into_inner() called on overlay-mode ShapeRegistry");
        self.entries
    }

    /// Allocate an identifier with the registry's lifetime: in the compilation
    /// arena in overlay mode, leaked in (once-per-process) builder mode.
    pub fn alloc_ident(&self, s: &str) -> Ident<'a> {
        match self.allocator {
            Some(allocator) => Ident::from_str_in(s, &allocator),
            None => Ident::from(&*s.to_string().leak()),
        }
    }

    /// Mint a unique anonymous shape id using a local non-atomic counter with a
    /// layer-disjoint prefix (`<base_N>`, `<tpl_N>`, `<local_N>`).
    fn next_anon_id(&mut self) -> Ident<'a> {
        let id = self.next_anon_counter;
        self.next_anon_counter += 1;
        let prefix = self.anon_prefix.as_str();
        match self.allocator {
            Some(allocator) => format_ident!(allocator, "<{prefix}_{id}>"),
            // Builder mode runs once per process to construct the static base
            // tables; its handful of generated ids are static data.
            None => Ident::from(&*format!("<{prefix}_{id}>").leak()),
        }
    }
}

impl Default for ShapeRegistry<'_> {
    fn default() -> Self {
        Self::new()
    }
}

impl Clone for ShapeRegistry<'_> {
    fn clone(&self) -> Self {
        Self {
            base: self.base,
            template_base: self.template_base.clone(),
            entries: self.entries.clone(),
            allocator: self.allocator,
            next_anon_counter: self.next_anon_counter,
            anon_prefix: self.anon_prefix,
        }
    }
}

// =============================================================================
// Builder functions (matching TS addFunction, addHook, addObject)
// =============================================================================

/// Add a non-hook function to a ShapeRegistry.
/// Returns a `Type::Function` representing the added function.
pub fn add_function<'a>(
    registry: &mut ShapeRegistry<'a>,
    properties: Vec<(Ident<'a>, Type<'a>)>,
    sig: FunctionSignatureBuilder<'a>,
    id: Option<Ident<'a>>,
    is_constructor: bool,
) -> Type<'a> {
    let shape_id = id.unwrap_or_else(|| registry.next_anon_id());
    let return_type = sig.return_type.clone();
    add_shape(
        registry,
        shape_id,
        properties,
        Some(FunctionSignature {
            positional_params: sig.positional_params,
            rest_param: sig.rest_param,
            return_value_kind: sig.return_value_kind,
            return_value_reason: sig.return_value_reason,
            callee_effect: sig.callee_effect,
            hook_kind: None,
            no_alias: sig.no_alias,
            mutable_only_if_operands_are_mutable: sig.mutable_only_if_operands_are_mutable,
            impure: sig.impure,
            impure_if_no_args: sig.impure_if_no_args,
            known_incompatible: sig.known_incompatible,
            canonical_name: sig.canonical_name,
            aliasing: sig.aliasing,
        }),
    );
    Type::Function { shape_id: Some(shape_id), return_type: Box::new(return_type), is_constructor }
}

/// Add a hook to a ShapeRegistry.
/// Returns a `Type::Function` representing the added hook.
pub fn add_hook<'a>(
    registry: &mut ShapeRegistry<'a>,
    sig: HookSignatureBuilder<'a>,
    id: Option<Ident<'a>>,
) -> Type<'a> {
    let shape_id = id.unwrap_or_else(|| registry.next_anon_id());
    let return_type = sig.return_type.clone();
    add_shape(
        registry,
        shape_id,
        Vec::new(),
        Some(FunctionSignature {
            positional_params: sig.positional_params,
            rest_param: sig.rest_param,
            return_value_kind: sig.return_value_kind,
            return_value_reason: sig.return_value_reason,
            callee_effect: sig.callee_effect,
            hook_kind: Some(sig.hook_kind),
            no_alias: sig.no_alias,
            mutable_only_if_operands_are_mutable: false,
            impure: false,
            impure_if_no_args: false,
            known_incompatible: sig.known_incompatible,
            canonical_name: None,
            aliasing: sig.aliasing,
        }),
    );
    Type::Function {
        shape_id: Some(shape_id),
        return_type: Box::new(return_type),
        is_constructor: false,
    }
}

/// Add an object to a ShapeRegistry.
/// Returns a `Type::Object` representing the added object.
pub fn add_object<'a>(
    registry: &mut ShapeRegistry<'a>,
    id: Option<Ident<'a>>,
    properties: Vec<(Ident<'a>, Type<'a>)>,
) -> Type<'a> {
    let shape_id = id.unwrap_or_else(|| registry.next_anon_id());
    add_shape(registry, shape_id, properties, None);
    Type::Object { shape_id: Some(shape_id) }
}

fn add_shape<'a>(
    registry: &mut ShapeRegistry<'a>,
    id: Ident<'a>,
    properties: Vec<(Ident<'a>, Type<'a>)>,
    function_type: Option<FunctionSignature>,
) {
    let shape = ObjectShape { properties: properties.into_iter().collect(), function_type };
    // Note: TS has an invariant that the id doesn't already exist. We use
    // insert which overwrites. In practice duplicates don't occur for built-in
    // shapes, and for user configs we want last-write-wins behavior.
    registry.insert(id, shape);
}

// =============================================================================
// Builder structs (to avoid large parameter lists)
// =============================================================================

/// Builder for non-hook function signatures.
pub struct FunctionSignatureBuilder<'a> {
    pub positional_params: Vec<Effect>,
    pub rest_param: Option<Effect>,
    pub return_type: Type<'a>,
    pub return_value_kind: ValueKind,
    pub return_value_reason: Option<ValueReason>,
    pub callee_effect: Effect,
    pub no_alias: bool,
    pub mutable_only_if_operands_are_mutable: bool,
    pub impure: bool,
    pub impure_if_no_args: bool,
    pub known_incompatible: Option<Cow<'static, str>>,
    pub canonical_name: Option<Cow<'static, str>>,
    pub aliasing: Option<AliasingSignatureConfig>,
}

impl Default for FunctionSignatureBuilder<'_> {
    fn default() -> Self {
        Self {
            positional_params: Vec::new(),
            rest_param: None,
            return_type: Type::Poly,
            return_value_kind: ValueKind::Mutable,
            return_value_reason: None,
            callee_effect: Effect::Read,
            no_alias: false,
            mutable_only_if_operands_are_mutable: false,
            impure: false,
            impure_if_no_args: false,
            known_incompatible: None,
            canonical_name: None,
            aliasing: None,
        }
    }
}

/// Builder for hook signatures.
pub struct HookSignatureBuilder<'a> {
    pub positional_params: Vec<Effect>,
    pub rest_param: Option<Effect>,
    pub return_type: Type<'a>,
    pub return_value_kind: ValueKind,
    pub return_value_reason: Option<ValueReason>,
    pub callee_effect: Effect,
    pub hook_kind: HookKind,
    pub no_alias: bool,
    pub known_incompatible: Option<Cow<'static, str>>,
    pub aliasing: Option<AliasingSignatureConfig>,
}

impl Default for HookSignatureBuilder<'_> {
    fn default() -> Self {
        Self {
            positional_params: Vec::new(),
            rest_param: None,
            return_type: Type::Poly,
            return_value_kind: ValueKind::Frozen,
            return_value_reason: None,
            callee_effect: Effect::Read,
            hook_kind: HookKind::Custom,
            no_alias: false,
            known_incompatible: None,
            aliasing: None,
        }
    }
}

// =============================================================================
// Default hook types used for unknown hooks
// =============================================================================

/// Default type for hooks when enableAssumeHooksFollowRulesOfReact is true.
/// Matches TS `DefaultNonmutatingHook`.
pub fn default_nonmutating_hook<'a>(registry: &mut ShapeRegistry<'a>) -> Type<'a> {
    add_hook(
        registry,
        HookSignatureBuilder {
            rest_param: Some(Effect::Freeze),
            return_type: Type::Poly,
            return_value_kind: ValueKind::Frozen,
            hook_kind: HookKind::Custom,
            aliasing: Some(AliasingSignatureConfig {
                receiver: "@receiver",
                params: &[],
                rest: Some("@rest"),
                returns: "@returns",
                temporaries: &[],
                effects: &[
                    // Freeze the arguments
                    AliasingEffectConfig::Freeze {
                        value: "@rest",
                        reason: ValueReason::HookCaptured,
                    },
                    // Returns a frozen value
                    AliasingEffectConfig::Create {
                        into: "@returns",
                        value: ValueKind::Frozen,
                        reason: ValueReason::HookReturn,
                    },
                    // May alias any arguments into the return
                    AliasingEffectConfig::Alias { from: "@rest", into: "@returns" },
                ],
            }),
            ..Default::default()
        },
        Some(static_ident!("DefaultNonmutatingHook")),
    )
}

/// Default type for hooks when enableAssumeHooksFollowRulesOfReact is false.
/// Matches TS `DefaultMutatingHook`.
pub fn default_mutating_hook<'a>(registry: &mut ShapeRegistry<'a>) -> Type<'a> {
    add_hook(
        registry,
        HookSignatureBuilder {
            rest_param: Some(Effect::ConditionallyMutate),
            return_type: Type::Poly,
            return_value_kind: ValueKind::Mutable,
            hook_kind: HookKind::Custom,
            ..Default::default()
        },
        Some(static_ident!("DefaultMutatingHook")),
    )
}
