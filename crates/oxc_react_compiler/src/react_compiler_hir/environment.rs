use std::{borrow::Cow, cell::RefCell, mem::take, ops::Deref, sync::Arc};

use cow_utils::CowUtils;
use rustc_hash::{FxHashMap, FxHashSet};

use oxc_allocator::{Allocator, ArenaVec, GetAllocator};
use oxc_diagnostics::{Diagnostics, OxcDiagnostic};
use oxc_index::IndexVec;
use oxc_span::Span;
use oxc_str::{CompactStr, Ident, IdentHashMap, IdentHashSet};
use oxc_syntax::{reference::ReferenceId, symbol::SymbolId};

use crate::{
    diagnostics::{self, ErrorCategory},
    react_compiler::entrypoint::imports::UidTable,
    react_compiler_hir::{
        environment_config::EnvironmentConfig,
        globals::{self, Global, GlobalRegistry},
        object_shape::{
            BUILT_IN_MIXED_READONLY_ID, FunctionSignature, FunctionSignatureBuilder, HookKind,
            HookSignatureBuilder, ObjectShape, ShapeRegistry, add_function, add_hook,
        },
        *,
    },
    scope::ScopeResolver,
};

/// Output mode for the compiler, mirrored from the entrypoint's CompilerOutputMode.
/// Stored on Environment so pipeline passes can access it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputMode {
    Ssr,
    Client,
    Lint,
}

/// Analysis identity for an aliasing-effect diagnostic, matching the effect
/// interning key granularity so identical errors collapse.
type AliasingDiagnosticKey = (IdentifierId, Cow<'static, str>, Option<Cow<'static, str>>);

/// Dedup key for the source-specific diagnostic payload. Keeping this separate
/// from [`AliasingDiagnosticKey`] lets effect interning collapse equivalent
/// errors without discarding the location selected for the retained effect.
#[derive(Debug, PartialEq, Eq, Hash)]
struct AliasingDiagnosticInstanceKey {
    identity: DiagnosticId,
    note: Option<Cow<'static, str>>,
    severity: u8,
    code_scope: Option<Cow<'static, str>>,
    code_number: Option<Cow<'static, str>>,
    url: Option<Cow<'static, str>>,
    labels: Vec<AliasingDiagnosticLabelKey>,
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct AliasingDiagnosticLabelKey {
    offset: u32,
    len: u32,
    primary: bool,
    text: Option<String>,
}

impl AliasingDiagnosticInstanceKey {
    fn new(identity: DiagnosticId, diagnostic: &OxcDiagnostic) -> Self {
        let labels = diagnostic
            .labels
            .iter()
            .map(|label| AliasingDiagnosticLabelKey {
                offset: label.offset(),
                len: label.len(),
                primary: label.primary(),
                text: label.label().map(str::to_owned),
            })
            .collect();

        Self {
            identity,
            note: diagnostic.note.clone(),
            severity: diagnostic.severity as u8,
            code_scope: diagnostic.code.scope.clone(),
            code_number: diagnostic.code.number.clone(),
            url: diagnostic.url.clone(),
            labels,
        }
    }
}

/// Shared-or-owned reference to [`EnvironmentConfig`].
///
/// Sharing via `Arc` avoids cloning `EnvironmentConfig` (and its `custom_hooks` /
/// `module_type_provider` maps) per function while still allowing rare
/// per-function overrides (async Server Components clearing
/// `validate_no_impure_functions_in_render`) without touching any middle-end pass.
pub enum EnvConfigRef {
    Shared(Arc<EnvironmentConfig>),
    Owned(Box<EnvironmentConfig>),
}

impl Deref for EnvConfigRef {
    type Target = EnvironmentConfig;

    #[inline]
    fn deref(&self) -> &EnvironmentConfig {
        match self {
            Self::Shared(config) => config,
            Self::Owned(config) => config,
        }
    }
}

impl EnvConfigRef {
    pub fn to_mut(&mut self) -> &mut EnvironmentConfig {
        match self {
            Self::Shared(config) => {
                *self = Self::Owned(Box::new((**config).clone()));
                match self {
                    Self::Owned(owned) => owned,
                    Self::Shared(_) => unreachable!(),
                }
            }
            Self::Owned(config) => config,
        }
    }
}

/// Pre-compiled, read-only environment registries for a given [`EnvironmentConfig`].
///
/// Shares `custom_hooks` and (optionally) pre-installed `module_type_provider`
/// shapes across every function in a file. Because it retains no `&Allocator`
/// after construction, it is `Send + Sync` and covariant in `'a`.
pub(crate) struct CompiledEnvironmentTemplate<'a> {
    config: Arc<EnvironmentConfig>,
    extra_shapes: Option<Arc<IdentHashMap<'a, ObjectShape<'a>>>>,
    extra_globals: Option<Arc<IdentHashMap<'a, Global<'a>>>>,
    module_types: Option<Arc<IdentHashMap<'a, Global<'a>>>>,
    module_type_errors: Option<Arc<IdentHashMap<'a, Vec<String>>>>,
    has_preinstalled_module_types: bool,
}

const _: fn() = || {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<CompiledEnvironmentTemplate<'static>>();
};

impl<'a> CompiledEnvironmentTemplate<'a> {
    /// Build a per-file template, optionally deferring `module_type_provider`
    /// installation to first-use on small files so unused provider modules cost
    /// zero work.
    pub(crate) fn for_file(
        config: EnvironmentConfig,
        allocator: &'a Allocator,
        preinstall_module_types: bool,
    ) -> Self {
        let config = Arc::new(config);
        let has_provider = preinstall_module_types
            && config.module_type_provider.as_ref().is_some_and(|m| !m.is_empty());
        if config.custom_hooks.is_empty() && !has_provider {
            return Self {
                config,
                extra_shapes: None,
                extra_globals: None,
                module_types: None,
                module_type_errors: None,
                has_preinstalled_module_types: preinstall_module_types,
            };
        }

        let mut shapes = ShapeRegistry::for_template(globals::base_shapes(), allocator);
        let mut global_registry = GlobalRegistry::with_base(globals::base_globals());

        for (hook_name, hook) in &config.custom_hooks {
            if global_registry.contains_key(hook_name) {
                continue;
            }
            let return_type = if hook.transitive_mixed_data {
                Type::Object { shape_id: Some(BUILT_IN_MIXED_READONLY_ID) }
            } else {
                Type::Poly
            };
            let hook_type = add_hook(
                &mut shapes,
                HookSignatureBuilder {
                    rest_param: Some(hook.effect_kind),
                    return_type,
                    return_value_kind: hook.value_kind,
                    hook_kind: HookKind::Custom,
                    no_alias: hook.no_alias,
                    ..Default::default()
                },
                None,
            );
            global_registry.insert(Ident::from_str_in(hook_name, &allocator), hook_type);
        }

        let mut module_types: IdentHashMap<'a, Global<'a>> = IdentHashMap::default();
        let mut module_type_errors: IdentHashMap<'a, Vec<String>> = IdentHashMap::default();
        if has_provider && let Some(provider) = &config.module_type_provider {
            for (module_name, type_config) in provider {
                let mut type_errors = Vec::new();
                let ty = globals::install_type_config(
                    &mut shapes,
                    type_config,
                    module_name,
                    &mut type_errors,
                );
                let module_ident = Ident::from_str_in(module_name, &allocator);
                module_types.insert(module_ident, ty);
                if !type_errors.is_empty() {
                    module_type_errors.insert(module_ident, type_errors);
                }
            }
        }

        let extra_shapes = shapes.into_entries();
        let extra_globals = global_registry.into_entries();
        Self {
            config,
            extra_shapes: (!extra_shapes.is_empty()).then(|| Arc::new(extra_shapes)),
            extra_globals: (!extra_globals.is_empty()).then(|| Arc::new(extra_globals)),
            module_types: (!module_types.is_empty()).then(|| Arc::new(module_types)),
            module_type_errors: (!module_type_errors.is_empty())
                .then(|| Arc::new(module_type_errors)),
            has_preinstalled_module_types: preinstall_module_types,
        }
    }

    #[inline]
    pub fn config(&self) -> &EnvironmentConfig {
        &self.config
    }
}

pub struct Environment<'a> {
    // Arena allocator for the compilation unit. HIR strings (identifier names,
    // shape ids, property keys) live here so they can be borrowed from the
    // source AST at lowering and emitted into the output AST without copies.
    pub allocator: &'a Allocator,

    // Counters
    pub next_block_id_counter: u32,
    pub next_scope_id_counter: u32,
    next_mutable_range_id_counter: u32,

    // Arenas (use direct field access for sliced borrows)
    pub identifiers: IndexVec<IdentifierId, Identifier<'a>>,
    pub types: IndexVec<TypeId, Type<'a>>,
    pub scopes: IndexVec<ScopeId, ReactiveScope<'a>>,
    pub functions: IndexVec<FunctionId, HirFunction<'a>>,

    // Error accumulation
    pub errors: Diagnostics,

    // Interned diagnostics for aliasing-effect errors (MutateFrozen/MutateGlobal/
    // Impure). Analysis identity is deduplicated separately from source-specific
    // diagnostic instances so effects stay `Copy` without losing their locations.
    // `RefCell` is needed because some effect-building passes hold `&Environment`.
    aliasing_diagnostic_dedup: RefCell<FxHashMap<AliasingDiagnosticKey, DiagnosticId>>,
    aliasing_diagnostic_instances: RefCell<IndexVec<DiagnosticInstanceId, OxcDiagnostic>>,
    aliasing_diagnostic_instance_dedup:
        RefCell<FxHashMap<AliasingDiagnosticInstanceKey, DiagnosticInstanceId>>,

    // Set during lowering when the function uses syntax the compiler can't handle
    // yet (currently `using`/`await using`, whose disposal semantics aren't
    // preserved). Signals the pipeline to skip compiling this function silently —
    // no diagnostic — while other functions in the file still compile.
    pub skip_compilation_reason: Option<&'static str>,

    // Function type classification (Component, Hook, Other)
    pub fn_type: ReactFunctionType,

    // Output mode (Client, Ssr, Lint)
    pub output_mode: OutputMode,

    // Whether the original function can receive outlined siblings without
    // escaping its lexical scope. Function declarations are inserted after
    // their source declaration; expression and arrow roots are appended to
    // the program body.
    pub allow_outer_lexical_outlining: bool,

    // Pre-resolved import local names for instrumentation/hook guards/memo cache.
    // Set by the program-level code before compilation.
    pub instrument_fn_name: Option<Ident<'a>>,
    pub instrument_gating_name: Option<Ident<'a>>,
    pub hook_guard_name: Option<Ident<'a>>,
    pub memo_cache_name: Option<Ident<'a>>,

    // Renames from lowering (collision suffixes like `name_0`), recorded per
    // resolved reference so codegen can rename identifiers inside preserved TS
    // type annotations by reference identity.
    pub renames: FxHashMap<ReferenceId, Ident<'a>>,

    // Hoisted identifiers: tracks which bindings have already been hoisted
    // via DeclareContext to avoid duplicate hoisting.
    hoisted_identifiers: FxHashSet<SymbolId>,

    // Unlike the TS implementation, track declarations whose pre-rename
    // identifier was `IdentifierName::Promoted` during `rename_variables` so
    // codegen can distinguish compiler temporaries from user declarations in
    // `for` initializers.
    pub(crate) promoted_declarations: FxHashSet<DeclarationId>,

    // Config flags for validation passes (kept for backwards compat with existing pipeline code)
    pub validate_preserve_existing_memoization_guarantees: bool,
    pub validate_no_set_state_in_render: bool,
    pub enable_preserve_existing_memoization_guarantees: bool,

    // Type system registries
    globals: GlobalRegistry<'a>,
    pure_tag_type: Option<TypeId>,
    pub shapes: ShapeRegistry<'a>,
    module_types: IdentHashMap<'a, Option<Global<'a>>>,
    module_type_errors: IdentHashMap<'a, Vec<String>>,
    template_module_types: Option<Arc<IdentHashMap<'a, Global<'a>>>>,
    template_module_type_errors: Option<Arc<IdentHashMap<'a, Vec<String>>>>,
    template_has_preinstalled_module_types: bool,
    reported_template_module_errors: IdentHashSet<'a>,

    // Environment configuration (feature flags, custom hooks, etc.)
    pub config: EnvConfigRef,

    // Outlined functions: functions extracted from the component during outlining passes
    outlined_functions: Vec<OutlinedFunctionEntry<'a>>,

    // Program-level UID state moved in for O(1) zero-clone collision checking
    // and moved back out to `ProgramContext` after compiling the function.
    uid_table: Option<UidTable>,
    fallback_uid_known_names: Option<IdentHashSet<'a>>,

    // Aggregated HIR feature bitflags across the top-level and all nested functions.
    pub all_fn_features: HirFeatures,
    pub nested_fn_features: HirFeatures,
    // Set during `analyse_functions` if any nested function has a direct Mutate / MutateTransitive effect.
    pub has_mutable_nested_fn: bool,
}

/// High-water cap for retaining a per-worker scratch arena across functions.
/// Outlier functions that grow the scratch arena past this limit release it
/// immediately so worker threads never pin multi-megabyte peak allocations.
const SCRATCH_MAX_RETAINED_BYTES: usize = 4 * 1024 * 1024;

const MAX_RETAINED_IDENT_CAP: usize = 4096;
const MAX_RETAINED_TYPE_CAP: usize = 4096;
const MAX_RETAINED_SCOPE_CAP: usize = 1024;
const MAX_RETAINED_FN_CAP: usize = 256;
const MAX_RETAINED_OUTLINED_CAP: usize = 64;
const MAX_RETAINED_SET_CAP: usize = 1024;
const MAX_RETAINED_DIAG_CAP: usize = 256;

/// Safely clear a `Vec` and rebind its lifetime parameter in place via stdlib's
/// `InPlaceIterable` specialization, avoiding heap reallocation whenever the
/// element types share identical size and alignment (same type at another lifetime).
fn rebind_empty_vec<TFrom, TTo>(mut vec: Vec<TFrom>, max_cap: usize) -> Vec<TTo> {
    vec.clear();
    if vec.capacity() > max_cap {
        return Vec::new();
    }
    vec.into_iter().map(|_| unreachable!()).collect()
}

/// Reusable heap capacities carried across function compilations inside a
/// [`CompilerWorkspace`]. All lifetime-bearing `Vec`s are stored empty at `'static`
/// and rebound in place with zero `unsafe`.
#[derive(Default)]
pub(crate) struct EnvironmentBuffers {
    identifiers: Vec<Identifier<'static>>,
    types: Vec<Type<'static>>,
    scopes: Vec<ReactiveScope<'static>>,
    functions: Vec<HirFunction<'static>>,
    outlined_functions: Vec<OutlinedFunctionEntry<'static>>,
    hoisted_identifiers: FxHashSet<SymbolId>,
    promoted_declarations: FxHashSet<DeclarationId>,
    aliasing_diagnostic_dedup: FxHashMap<AliasingDiagnosticKey, DiagnosticId>,
    aliasing_diagnostic_instances: IndexVec<DiagnosticInstanceId, OxcDiagnostic>,
    aliasing_diagnostic_instance_dedup:
        FxHashMap<AliasingDiagnosticInstanceKey, DiagnosticInstanceId>,
}

/// Reusable scratch memory for compiling or linting React functions.
///
/// Keeps ephemeral HIR and `ReactiveFunction` allocations in a dedicated
/// resettable scratch [`Allocator`] separate from the caller's AST arena, while
/// recycling [`Environment`] buffer capacities across functions and files.
pub(crate) struct CompilerWorkspace {
    scratch: Allocator,
    env_buffers: EnvironmentBuffers,
}

impl Default for CompilerWorkspace {
    fn default() -> Self {
        Self::new()
    }
}

impl CompilerWorkspace {
    pub(crate) fn new() -> Self {
        Self { scratch: Allocator::default(), env_buffers: EnvironmentBuffers::default() }
    }

    #[inline]
    pub(crate) fn split_parts(&mut self) -> (&Allocator, &mut EnvironmentBuffers) {
        (&self.scratch, &mut self.env_buffers)
    }

    /// Reset the scratch arena after compiling a function, releasing it if an
    /// outlier function expanded it past the retention cap.
    pub(crate) fn reset_scratch(&mut self) {
        if self.scratch.capacity() > SCRATCH_MAX_RETAINED_BYTES {
            self.scratch = Allocator::default();
        } else {
            self.scratch.reset();
        }
    }
}

/// An outlined function entry, stored on Environment during compilation.
/// Corresponds to TS `{ fn: HIRFunction, type: ReactFunctionType | null }`.
#[derive(Debug)]
pub struct OutlinedFunctionEntry<'a> {
    pub func: HirFunction<'a>,
    pub fn_type: Option<ReactFunctionType>,
}

impl<'a> GetAllocator<'a> for Environment<'a> {
    fn allocator(&self) -> &'a Allocator {
        self.allocator
    }
}

impl<'a> Environment<'a> {
    /// Create a new Environment backed by `allocator`, sharing a per-file
    /// [`CompiledEnvironmentTemplate`] and reusing heap capacities from `buffers`
    /// without cloning `EnvironmentConfig` or rebuilding custom-hook / reanimated
    /// shapes per function.
    pub(crate) fn from_template_and_buffers<'tpl: 'a>(
        allocator: &'a Allocator,
        template: &CompiledEnvironmentTemplate<'tpl>,
        buffers: &mut EnvironmentBuffers,
    ) -> Self {
        let config = &template.config;
        let shapes = ShapeRegistry::with_base_and_template(
            globals::base_shapes(),
            template.extra_shapes.clone(),
            allocator,
        );
        let global_registry = GlobalRegistry::with_base_and_template(
            globals::base_globals(),
            template.extra_globals.clone(),
        );

        Self {
            allocator,
            next_block_id_counter: 0,
            next_scope_id_counter: 0,
            next_mutable_range_id_counter: 0,
            identifiers: IndexVec::from_vec(rebind_empty_vec(
                take(&mut buffers.identifiers),
                MAX_RETAINED_IDENT_CAP,
            )),
            types: IndexVec::from_vec(rebind_empty_vec(
                take(&mut buffers.types),
                MAX_RETAINED_TYPE_CAP,
            )),
            scopes: IndexVec::from_vec(rebind_empty_vec(
                take(&mut buffers.scopes),
                MAX_RETAINED_SCOPE_CAP,
            )),
            functions: IndexVec::from_vec(rebind_empty_vec(
                take(&mut buffers.functions),
                MAX_RETAINED_FN_CAP,
            )),
            errors: Diagnostics::new(),
            aliasing_diagnostic_dedup: RefCell::new(take(&mut buffers.aliasing_diagnostic_dedup)),
            aliasing_diagnostic_instances: RefCell::new(take(
                &mut buffers.aliasing_diagnostic_instances,
            )),
            aliasing_diagnostic_instance_dedup: RefCell::new(take(
                &mut buffers.aliasing_diagnostic_instance_dedup,
            )),
            skip_compilation_reason: None,
            fn_type: ReactFunctionType::Other,
            output_mode: OutputMode::Client,
            allow_outer_lexical_outlining: false,
            instrument_fn_name: None,
            instrument_gating_name: None,
            hook_guard_name: None,
            memo_cache_name: None,
            renames: FxHashMap::default(),
            hoisted_identifiers: take(&mut buffers.hoisted_identifiers),
            promoted_declarations: take(&mut buffers.promoted_declarations),
            validate_preserve_existing_memoization_guarantees: config
                .validate_preserve_existing_memoization_guarantees,
            validate_no_set_state_in_render: config.validate_no_set_state_in_render,
            enable_preserve_existing_memoization_guarantees: config
                .enable_preserve_existing_memoization_guarantees,
            globals: global_registry,
            pure_tag_type: None,
            shapes,
            module_types: IdentHashMap::default(),
            module_type_errors: IdentHashMap::default(),
            template_module_types: template.module_types.clone(),
            template_module_type_errors: template.module_type_errors.clone(),
            template_has_preinstalled_module_types: template.has_preinstalled_module_types,
            reported_template_module_errors: IdentHashSet::default(),
            config: EnvConfigRef::Shared(Arc::clone(&template.config)),
            outlined_functions: rebind_empty_vec(
                take(&mut buffers.outlined_functions),
                MAX_RETAINED_OUTLINED_CAP,
            ),
            uid_table: None,
            fallback_uid_known_names: None,
            all_fn_features: HirFeatures::empty(),
            nested_fn_features: HirFeatures::empty(),
            has_mutable_nested_fn: false,
        }
    }

    /// Clear and return reusable heap allocations back into `buffers` before
    /// dropping the environment and resetting the scratch arena.
    pub(crate) fn recycle_buffers(self, buffers: &mut EnvironmentBuffers) {
        buffers.identifiers = rebind_empty_vec(self.identifiers.raw, MAX_RETAINED_IDENT_CAP);
        buffers.types = rebind_empty_vec(self.types.raw, MAX_RETAINED_TYPE_CAP);
        buffers.scopes = rebind_empty_vec(self.scopes.raw, MAX_RETAINED_SCOPE_CAP);
        buffers.functions = rebind_empty_vec(self.functions.raw, MAX_RETAINED_FN_CAP);
        buffers.outlined_functions =
            rebind_empty_vec(self.outlined_functions, MAX_RETAINED_OUTLINED_CAP);

        let mut hoisted = self.hoisted_identifiers;
        hoisted.clear();
        buffers.hoisted_identifiers =
            if hoisted.capacity() <= MAX_RETAINED_SET_CAP { hoisted } else { FxHashSet::default() };

        let mut promoted = self.promoted_declarations;
        promoted.clear();
        buffers.promoted_declarations = if promoted.capacity() <= MAX_RETAINED_SET_CAP {
            promoted
        } else {
            FxHashSet::default()
        };

        let mut diag_dedup = self.aliasing_diagnostic_dedup.into_inner();
        diag_dedup.clear();
        buffers.aliasing_diagnostic_dedup = if diag_dedup.capacity() <= MAX_RETAINED_DIAG_CAP {
            diag_dedup
        } else {
            FxHashMap::default()
        };

        let mut diag_instances = self.aliasing_diagnostic_instances.into_inner();
        diag_instances.clear();
        buffers.aliasing_diagnostic_instances =
            if diag_instances.raw.capacity() <= MAX_RETAINED_DIAG_CAP {
                diag_instances
            } else {
                IndexVec::new()
            };

        let mut diag_inst_dedup = self.aliasing_diagnostic_instance_dedup.into_inner();
        diag_inst_dedup.clear();
        buffers.aliasing_diagnostic_instance_dedup =
            if diag_inst_dedup.capacity() <= MAX_RETAINED_DIAG_CAP {
                diag_inst_dedup
            } else {
                FxHashMap::default()
            };
    }

    pub fn next_block_id(&mut self) -> BlockId {
        let id = BlockId::from_usize(self.next_block_id_counter as usize);
        self.next_block_id_counter += 1;
        id
    }

    pub(crate) fn is_promoted_declaration(&self, declaration_id: DeclarationId) -> bool {
        self.promoted_declarations.contains(&declaration_id)
    }

    /// Create a new MutableRange with a unique ID.
    /// Use this when creating a logically new range (not copying an existing one).
    /// To copy a range preserving its identity, use `.clone()` instead.
    pub fn new_mutable_range(
        &mut self,
        start: EvaluationOrder,
        end: EvaluationOrder,
    ) -> MutableRange {
        let id = MutableRangeId::from_usize(self.next_mutable_range_id_counter as usize);
        self.next_mutable_range_id_counter += 1;
        MutableRange { id, start, end }
    }

    /// Allocate a new Identifier in the arena with default values,
    /// returns its IdentifierId.
    pub fn next_identifier_id(&mut self) -> IdentifierId {
        let id = self.identifiers.next_idx();
        let type_id = self.make_type();
        let mutable_range = self.new_mutable_range(EvaluationOrder::UNSET, EvaluationOrder::UNSET);
        self.identifiers.push(Identifier {
            id,
            declaration_id: DeclarationId::from_usize(id.index()),
            name: None,
            mutable_range,
            scope: None,
            type_: type_id,
            span: None,
        });
        id
    }

    /// Allocate a new ReactiveScope in the arena, returns its ScopeId.
    pub fn next_scope_id(&mut self) -> ScopeId {
        let id = ScopeId::from_usize(self.next_scope_id_counter as usize);
        self.next_scope_id_counter += 1;
        let range = self.new_mutable_range(EvaluationOrder::UNSET, EvaluationOrder::UNSET);
        self.scopes.push(ReactiveScope {
            id,
            range,
            dependencies: ArenaVec::new_in(&self.allocator),
            declarations: ArenaVec::new_in(&self.allocator),
            reassignments: ArenaVec::new_in(&self.allocator),
            early_return_value: None,
            merged: ArenaVec::new_in(&self.allocator),
            span: None,
        });
        id
    }

    /// Allocate a new Type in the arena, returns its TypeId.
    fn next_type_id(&mut self) -> TypeId {
        let id = self.types.next_idx();
        self.types.push(Type::Var { id });
        id
    }

    /// Allocate a new Type (TypeVar) in the arena, returns its TypeId.
    pub fn make_type(&mut self) -> TypeId {
        self.next_type_id()
    }

    pub fn add_function(&mut self, func: HirFunction<'a>) -> FunctionId {
        let id = self.functions.next_idx();
        self.functions.push(func);
        id
    }

    pub fn record_error(&mut self, diagnostic: OxcDiagnostic) -> Result<(), OxcDiagnostic> {
        if ErrorCategory::Invariant.matches(&diagnostic) {
            self.errors.push(diagnostic.clone());
            return Err(diagnostic);
        }
        self.errors.push(diagnostic);
        Ok(())
    }

    pub fn record_diagnostic(&mut self, diagnostic: OxcDiagnostic) {
        self.errors.push(diagnostic);
    }

    /// Intern an aliasing-effect diagnostic into the environment-owned side tables.
    /// Analysis-equivalent diagnostics share an identity, while source-specific
    /// instances retain their own labels. Takes `&self` (interior mutability)
    /// because some effect-building passes only hold `&Environment`.
    pub fn intern_aliasing_diagnostic(
        &self,
        place: IdentifierId,
        diagnostic: OxcDiagnostic,
    ) -> AliasingDiagnostic {
        let key = (place, diagnostic.message.clone(), diagnostic.help.clone());
        let identity = {
            let mut dedup = self.aliasing_diagnostic_dedup.borrow_mut();
            if let Some(&id) = dedup.get(&key) {
                id
            } else {
                let id = DiagnosticId::from_usize(dedup.len());
                dedup.insert(key, id);
                id
            }
        };

        let key = AliasingDiagnosticInstanceKey::new(identity, &diagnostic);
        let instance = {
            let mut dedup = self.aliasing_diagnostic_instance_dedup.borrow_mut();
            if let Some(&id) = dedup.get(&key) {
                id
            } else {
                let id = self.aliasing_diagnostic_instances.borrow().next_idx();
                self.aliasing_diagnostic_instances.borrow_mut().push(diagnostic);
                dedup.insert(key, id);
                id
            }
        };

        AliasingDiagnostic::new(identity, instance)
    }

    /// Clone the source-specific aliasing-effect diagnostic for emission.
    pub fn aliasing_diagnostic(&self, diagnostic: AliasingDiagnostic) -> OxcDiagnostic {
        self.aliasing_diagnostic_instances.borrow()[diagnostic.instance()].clone()
    }

    pub fn has_errors(&self) -> bool {
        !self.errors.is_empty()
    }

    /// Check if any recorded errors have Invariant category.
    /// In TS, Invariant errors throw immediately from recordError(),
    /// which aborts the current operation.
    pub fn has_invariant_errors(&self) -> bool {
        self.errors.iter().any(|d| ErrorCategory::Invariant.matches(d))
    }

    /// Take the accumulated errors, to be returned at the end of the pipeline.
    pub fn take_errors(&mut self) -> Diagnostics {
        take(&mut self.errors)
    }

    /// Take only the Invariant errors, leaving non-Invariant errors in place.
    /// In TS, Invariant errors throw as a separate error, so only the
    /// Invariant error is surfaced.
    pub fn take_invariant_errors(&mut self) -> Diagnostics {
        let (invariant, remaining): (Vec<_>, Vec<_>) =
            take(&mut self.errors).into_iter().partition(|d| ErrorCategory::Invariant.matches(d));
        self.errors = remaining.into();
        invariant.into()
    }

    /// Check if a binding has been hoisted (via DeclareContext) already.
    pub fn is_hoisted_identifier(&self, binding_id: SymbolId) -> bool {
        self.hoisted_identifiers.contains(&binding_id)
    }

    /// Mark a binding as hoisted.
    pub fn add_hoisted_identifier(&mut self, binding_id: SymbolId) {
        self.hoisted_identifiers.insert(binding_id);
    }

    // =========================================================================
    // Type resolution methods (ported from Environment.ts)
    // =========================================================================

    /// Resolve a non-local binding to its type. Ported from TS `getGlobalDeclaration`.
    ///
    /// The `span` parameter is used for error diagnostics when validating module type
    /// configurations. Pass `None` if no source location is available.
    pub fn get_global_declaration(
        &mut self,
        binding: &NonLocalBinding,
        span: Option<Span>,
    ) -> Result<Option<Global<'a>>, OxcDiagnostic> {
        match binding {
            NonLocalBinding::ModuleLocal { name, .. } => {
                if is_hook_name(name) {
                    Ok(Some(self.get_custom_hook_type()))
                } else {
                    Ok(None)
                }
            }
            NonLocalBinding::Global { name, .. } => {
                if let Some(ty) = self.globals.get(name) {
                    return Ok(Some(ty.clone()));
                }
                if is_hook_name(name) { Ok(Some(self.get_custom_hook_type())) } else { Ok(None) }
            }
            NonLocalBinding::ImportSpecifier { name, module, imported } => {
                if self.is_known_react_module(module) {
                    if let Some(ty) = self.globals.get(imported) {
                        return Ok(Some(ty.clone()));
                    }
                    if is_hook_name(imported) || is_hook_name(name) {
                        return Ok(Some(self.get_custom_hook_type()));
                    }
                    return Ok(None);
                }

                // Try module type provider. We resolve first, then do property
                // lookup on the cloned result to avoid double-borrow of self.
                let module_type = self.resolve_module_type(module);

                // Check for module type validation errors (hook-name vs hook-type mismatches)
                if let Some(first_error) = self.take_module_type_error(module.as_str()) {
                    self.record_error(diagnostics::config_invalid_type_configuration_module(
                        first_error,
                        span,
                    ))?;
                }

                if let Some(module_type) = module_type
                    && let Some(imported_type) =
                        Self::get_property_type_from_shapes(&self.shapes, &module_type, imported)
                {
                    return Ok(Some(imported_type));
                }

                if is_hook_name(imported) || is_hook_name(name) {
                    Ok(Some(self.get_custom_hook_type()))
                } else {
                    Ok(None)
                }
            }
            NonLocalBinding::ImportDefault { name, module }
            | NonLocalBinding::ImportNamespace { name, module } => {
                let is_default = matches!(binding, NonLocalBinding::ImportDefault { .. });

                if self.is_known_react_module(module) {
                    if let Some(ty) = self.globals.get(name) {
                        return Ok(Some(ty.clone()));
                    }
                    if is_hook_name(name) {
                        return Ok(Some(self.get_custom_hook_type()));
                    }
                    return Ok(None);
                }

                let module_type = self.resolve_module_type(module);

                // Check for module type validation errors (hook-name vs hook-type mismatches)
                if let Some(first_error) = self.take_module_type_error(module.as_str()) {
                    self.record_error(diagnostics::config_invalid_type_configuration_module_2(
                        first_error,
                        span,
                    ))?;
                }

                if let Some(module_type) = module_type {
                    let imported_type = if is_default {
                        Self::get_property_type_from_shapes(&self.shapes, &module_type, "default")
                    } else {
                        Some(module_type)
                    };
                    if let Some(imported_type) = imported_type {
                        // Validate hook-name vs hook-type consistency for module name
                        let expect_hook = is_hook_name(module);
                        let is_hook =
                            self.get_hook_kind_for_type(&imported_type).ok().flatten().is_some();
                        if expect_hook != is_hook {
                            self.record_error(diagnostics::invalid_module_type(
                                module.as_str(),
                                expect_hook,
                                span,
                            ))?;
                        }
                        return Ok(Some(imported_type));
                    }
                }

                if is_hook_name(name) { Ok(Some(self.get_custom_hook_type())) } else { Ok(None) }
            }
        }
    }

    /// Static helper: resolve a property type using only the shapes registry.
    /// Used internally to avoid double-borrow of `self`. Includes hook-name
    /// fallback matching TS `getPropertyType`.
    fn get_property_type_from_shapes(
        shapes: &ShapeRegistry<'a>,
        receiver: &Type<'a>,
        property: &str,
    ) -> Option<Type<'a>> {
        let shape_id = match receiver {
            Type::Object { shape_id } | Type::Function { shape_id, .. } => shape_id.as_deref(),
            _ => None,
        };
        if let Some(shape_id) = shape_id {
            let shape = shapes.get(shape_id)?;
            if let Some(ty) = shape.properties.get(property) {
                return Some(ty.clone());
            }
            if let Some(ty) = shape.properties.get("*") {
                return Some(ty.clone());
            }
            // Hook-name fallback: callers that need the custom hook type
            // check is_hook_name after this returns None, which produces
            // the same result as the TS getPropertyType hook-name fallback.
        }
        None
    }

    /// Get the function signature for a function type.
    /// Ported from TS `getFunctionSignature`.
    pub fn get_function_signature(
        &self,
        ty: &Type,
    ) -> Result<Option<&FunctionSignature>, OxcDiagnostic> {
        let shape_id = match ty {
            Type::Function { shape_id, .. } => shape_id.as_deref(),
            _ => return Ok(None),
        };
        if let Some(shape_id) = shape_id {
            let shape = self
                .shapes
                .get(shape_id)
                .ok_or_else(|| diagnostics::cannot_resolve_shape(shape_id))?;
            return Ok(shape.function_type.as_ref());
        }
        Ok(None)
    }

    /// Get the hook kind for a type, if it represents a hook.
    /// Ported from TS `getHookKindForType` in HIR.ts.
    pub fn get_hook_kind_for_type(&self, ty: &Type) -> Result<Option<&HookKind>, OxcDiagnostic> {
        Ok(self.get_function_signature(ty)?.and_then(|sig| sig.hook_kind.as_ref()))
    }

    fn take_module_type_error(&mut self, module: &str) -> Option<String> {
        if !self.module_type_errors.is_empty()
            && let Some(errors) = self.module_type_errors.remove(module)
        {
            return errors.into_iter().next();
        }
        if let Some(tpl_errors) = &self.template_module_type_errors
            && let Some((&key, errors)) = tpl_errors.get_key_value(module)
            && self.reported_template_module_errors.insert(key)
        {
            return errors.first().cloned();
        }
        None
    }

    /// Resolve the module type provider for a given module name.
    /// Checks static `react-native-reanimated`, local cache, pre-installed template,
    /// `config.module_type_provider` (when not pre-installed), and finally static
    /// built-in `defaultModuleTypeProvider` entries.
    fn resolve_module_type(&mut self, module_name: &str) -> Option<Global<'a>> {
        if module_name == "react-native-reanimated"
            && self.config.enable_custom_type_definition_for_reanimated
        {
            return Some(globals::reanimated_module_type().clone());
        }

        if !self.module_types.is_empty()
            && let Some(cached) = self.module_types.get(module_name)
        {
            return cached.clone();
        }

        if let Some(tpl) = &self.template_module_types
            && let Some(ty) = tpl.get(module_name)
        {
            return Some(ty.clone());
        }

        if !self.template_has_preinstalled_module_types
            && let Some(config) = self
                .config
                .module_type_provider
                .as_ref()
                .and_then(|map| map.get(module_name).cloned())
        {
            let mut type_errors: Vec<String> = Vec::new();
            let ty = globals::install_type_config(
                &mut self.shapes,
                &config,
                module_name,
                &mut type_errors,
            );
            let module_ident = Ident::from_str_in(module_name, &self.allocator);
            if !type_errors.is_empty() {
                self.module_type_errors.entry(module_ident).or_default().extend(type_errors);
            }
            self.module_types.insert(module_ident, Some(ty.clone()));
            return Some(ty);
        }

        globals::default_module_type(module_name).cloned()
    }

    /// Unlike the TS implementation, Oxlint can declare a tag invocation read-only.
    /// Keep its signature separate from the binding so calls retain their normal effects.
    pub fn pure_tag_type(&mut self) -> TypeId {
        *self.pure_tag_type.get_or_insert_with(|| {
            let ty = add_function(
                &mut self.shapes,
                Vec::new(),
                // A pure tag can return a substitution without mutating it.
                FunctionSignatureBuilder {
                    rest_param: Some(Effect::Capture),
                    ..Default::default()
                },
                None,
                false,
            );
            self.types.push(ty)
        })
    }

    pub fn tag_type(&self, tag: &Place, fallback: Option<TypeId>) -> TypeId {
        let inferred = self.identifiers[tag.identifier].type_;
        if let Some(fallback) = fallback
            && matches!(self.get_function_signature(&self.types[inferred]), Ok(None))
        {
            return fallback;
        }
        inferred
    }

    pub fn is_known_react_module(&self, module_name: &str) -> bool {
        let lower = module_name.cow_to_lowercase();
        lower == "react" || lower == "react-dom"
    }

    fn get_custom_hook_type(&mut self) -> Global<'a> {
        if self.config.enable_assume_hooks_follow_rules_of_react {
            globals::default_nonmutating_hook_type().clone()
        } else {
            globals::default_mutating_hook_type().clone()
        }
    }

    /// Public accessor for the custom hook type, used by InferTypes for
    /// property resolution fallback when a property name looks like a hook.
    pub fn get_custom_hook_type_opt(&mut self) -> Option<Global<'a>> {
        Some(self.get_custom_hook_type())
    }

    /// Get a reference to the globals registry.
    pub fn globals(&self) -> &GlobalRegistry<'a> {
        &self.globals
    }

    /// Generate a globally unique identifier name, analogous to TS
    /// `generateGloballyUniqueIdentifierName` which delegates to Babel's
    /// `scope.generateUidIdentifier`. Matches Babel's naming convention:
    /// first name is `_<name>`, subsequent are `_<name>2`, `_<name>3`, etc.
    /// Also applies Babel's `toIdentifier` sanitization on the input name.
    ///
    /// Uses borrowed program-level known names, lazy `ScopeResolver` symbol
    /// lookup, and monotonic per-prefix counters so generating `U` outlined
    /// names in a file is O(U) with zero arena allocations for failed probes.
    pub fn generate_globally_unique_identifier_name(
        &mut self,
        name: Option<&str>,
        scope: Option<&ScopeResolver<'_>>,
    ) -> Ident<'a> {
        use std::fmt::Write as _;

        let uid_base: Cow<'_, str> = match name {
            None | Some("temp") => Cow::Borrowed("temp"),
            Some(base) => sanitize_uid_base(base),
        };

        if self.uid_table.is_none() && scope.is_none() && self.fallback_uid_known_names.is_none() {
            let mut known = IdentHashSet::default();
            for id in &self.identifiers {
                if let Some(name) = &id.name {
                    known.insert(Ident::from(name.value()));
                }
            }
            self.fallback_uid_known_names = Some(known);
        }

        let mut i = self
            .uid_table
            .as_ref()
            .and_then(|t| t.next_counters.get(uid_base.as_ref()).copied())
            .unwrap_or(1);

        let mut candidate_buf = String::with_capacity(uid_base.len() + 8);
        let uid = loop {
            candidate_buf.clear();
            candidate_buf.push('_');
            candidate_buf.push_str(&uid_base);
            if i > 1 {
                let _ = write!(candidate_buf, "{i}");
            }
            i += 1;
            let candidate = candidate_buf.as_str();
            let collides = self
                .uid_table
                .as_ref()
                .is_some_and(|t| t.known_referenced_names.contains(candidate))
                || scope.is_some_and(|sc| sc.has_symbol_name(candidate))
                || self.fallback_uid_known_names.as_ref().is_some_and(|s| s.contains(candidate));
            if !collides {
                break Ident::from_str_in(candidate, &self.allocator);
            }
        };

        if let Some(table) = &mut self.uid_table {
            table.known_referenced_names.insert(CompactStr::from(uid.as_str()));
            if let Some(slot) = table.next_counters.get_mut(uid_base.as_ref()) {
                *slot = i;
            } else {
                table.next_counters.insert(uid_base.into_owned(), i);
            }
        } else if let Some(known) = &mut self.fallback_uid_known_names {
            known.insert(uid);
        }
        uid
    }

    pub(crate) fn set_uid_table(&mut self, table: UidTable) {
        self.uid_table = Some(table);
    }

    pub(crate) fn take_uid_table(&mut self) -> Option<UidTable> {
        self.uid_table.take()
    }

    pub(crate) fn has_uid_known_name(&self, name: &str) -> bool {
        self.uid_table.as_ref().is_some_and(|t| t.known_referenced_names.contains(name))
    }

    /// Record an outlined function (extracted during outlineFunctions or outlineJSX).
    /// Corresponds to TS `env.outlineFunction(fn, type)`.
    pub fn outline_function(&mut self, func: HirFunction<'a>, fn_type: Option<ReactFunctionType>) {
        self.outlined_functions.push(OutlinedFunctionEntry { func, fn_type });
    }

    /// Take the outlined functions, leaving the vec empty.
    pub fn take_outlined_functions(&mut self) -> Vec<OutlinedFunctionEntry<'a>> {
        take(&mut self.outlined_functions)
    }

    /// Whether memoization is enabled for this compilation.
    /// Ported from TS `get enableMemoization()` in Environment.ts.
    /// Returns true for client/lint modes, false for SSR.
    pub fn enable_memoization(&self) -> bool {
        match self.output_mode {
            OutputMode::Client | OutputMode::Lint => true,
            OutputMode::Ssr => false,
        }
    }

    /// Whether validations are enabled for this compilation.
    /// Ported from TS `get enableValidations()` in Environment.ts.
    pub fn enable_validations(&self) -> bool {
        match self.output_mode {
            OutputMode::Client | OutputMode::Lint | OutputMode::Ssr => true,
        }
    }

    // =========================================================================
    // ID-based type helper methods
    // =========================================================================

    /// Check whether the function type for an identifier has a noAlias signature.
    /// Looks up the identifier's type and checks its function signature.
    pub fn has_no_alias_signature(&self, identifier_id: IdentifierId) -> bool {
        let ty = &self.types[self.identifiers[identifier_id].type_];
        self.get_function_signature(ty).ok().flatten().is_some_and(|sig| sig.no_alias)
    }

    /// Get the hook kind for an identifier, if its type represents a hook.
    /// Looks up the identifier's type and delegates to `get_hook_kind_for_type`.
    pub fn get_hook_kind_for_id(
        &self,
        identifier_id: IdentifierId,
    ) -> Result<Option<&HookKind>, OxcDiagnostic> {
        let ty = &self.types[self.identifiers[identifier_id].type_];
        self.get_hook_kind_for_type(ty)
    }
}

/// Apply Babel's `toIdentifier` + `generateUid` prefix/suffix sanitization.
fn sanitize_uid_base(base: &str) -> Cow<'_, str> {
    let mut camel = String::with_capacity(base.len());
    let mut started = false;
    let mut pending_dash = false;
    for c in base.chars() {
        let is_ident = c.is_ascii_alphanumeric() || c == '_' || c == '$';
        if !started {
            if !is_ident || c.is_ascii_digit() {
                continue;
            }
            started = true;
            camel.push(c);
        } else if !is_ident {
            pending_dash = true;
        } else if pending_dash {
            pending_dash = false;
            for uc in c.to_uppercase() {
                camel.push(uc);
            }
        } else {
            camel.push(c);
        }
    }
    let stripped = camel.trim_start_matches('_').trim_end_matches(|c: char| c.is_ascii_digit());
    if stripped.is_empty() {
        Cow::Borrowed("temp")
    } else if stripped.len() == camel.len() {
        Cow::Owned(camel)
    } else {
        Cow::Owned(stripped.to_owned())
    }
}

/// Check if a name matches the React hook naming convention: `use[A-Z0-9]`.
/// Ported from TS `isHookName` in Environment.ts.
pub fn is_hook_name(name: &str) -> bool {
    if name.len() < 4 {
        return false;
    }
    if !name.starts_with("use") {
        return false;
    }
    let fourth_char = name.as_bytes()[3];
    fourth_char.is_ascii_uppercase() || fourth_char.is_ascii_digit()
}
