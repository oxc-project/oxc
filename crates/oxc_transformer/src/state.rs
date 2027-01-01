use std::{
    mem,
    path::{Path, PathBuf},
};

use oxc_ast::ast::Class;
use oxc_diagnostics::OxcDiagnostic;
use oxc_span::SourceType;
use oxc_syntax::scope::ScopeId;
use rustc_hash::FxHashMap;

use crate::{
    CompilerAssumptions, DecoratorMode, EnvOptions, HelperLoaderOptions, Module, TransformOptions,
    common::{
        class_lowering::{ClassLowering, ClassLoweringDecisions},
        class_transform::ClassTransform,
        helper_loader::HelperLoaderStore,
        module_imports::ModuleImportsStore,
        statement_injector::StatementInjectorStore,
        top_level_statements::TopLevelStatementsStore,
        var_declarations::VarDeclarationsStore,
    },
};

/// Where `ClassProperties` placed instance initializers for an existing constructor.
#[derive(Clone, Copy, Debug)]
pub enum LoweredConstructorInitsLocation {
    /// Inserted directly as statements in `constructor.body.statements`.
    ConstructorBody,
    /// Inserted inside the `var _super = (..._args) => (super(..._args), <inits...>, this);`
    /// sequence expression at `constructor.body.statements[0]`.
    SuperFnInsideConstructor,
}

/// Initializer positions recorded by `ClassProperties` when it inserts instance initializers for
/// an existing constructor, so the TypeScript transform can place constructor parameter property
/// initializations in the right position relative to them.
#[derive(Clone, Copy, Debug)]
pub struct LoweredConstructorInits {
    /// Where the instance initializers were inserted.
    pub location: LoweredConstructorInitsLocation,
    /// Index right after private method installation and decorator `addInitializer` callbacks,
    /// and before other instance field initializers.
    pub after_method_inits: usize,
    /// Index right after all inserted instance initializers (including field initializers).
    pub after_all_inits: usize,
}

pub struct TransformState<'a> {
    errors: Vec<OxcDiagnostic>,

    /// <https://babeljs.io/docs/options#filename>
    pub filename: String,

    /// Source path in the form of `<CWD>/path/to/file/input.js`
    pub source_path: PathBuf,

    pub source_type: SourceType,

    pub source_text: &'a str,

    pub module: Module,

    pub assumptions: CompilerAssumptions,

    // Helpers
    /// Manage helper loading
    pub helper_loader: HelperLoaderStore<'a>,
    /// Manage import statement globally
    pub module_imports: ModuleImportsStore<'a>,
    /// Manage inserting `var` statements globally
    pub var_declarations: VarDeclarationsStore<'a>,
    /// Manage inserting statements immediately before or after the target statement
    pub statement_injector: StatementInjectorStore<'a>,
    /// Manage inserting statements at top of program globally
    pub top_level_statements: TopLevelStatementsStore<'a>,

    // State for multiple plugins interacting
    /// Ownership of class field and static block lowering, shared by cooperating transforms.
    pub class_transform: ClassTransform,
    /// Recorded lowering decisions per class, shared by cooperating transforms.
    class_lowering_decisions: ClassLoweringDecisions,
    /// Constructor initializer positions recorded by `ClassProperties` for TypeScript constructors
    /// with parameter properties, keyed by constructor `ScopeId`.
    lowered_constructor_inits: FxHashMap<ScopeId, LoweredConstructorInits>,
}

impl Default for TransformState<'_> {
    fn default() -> Self {
        Self {
            errors: vec![],
            filename: String::from("unknown"),
            source_path: PathBuf::new(),
            source_type: SourceType::default(),
            source_text: "",
            module: Module::default(),
            assumptions: CompilerAssumptions::default(),
            helper_loader: HelperLoaderStore::new(&HelperLoaderOptions::default()),
            module_imports: ModuleImportsStore::new(),
            var_declarations: VarDeclarationsStore::new(),
            statement_injector: StatementInjectorStore::new(),
            top_level_statements: TopLevelStatementsStore::new(),
            class_transform: ClassTransform::default(),
            class_lowering_decisions: ClassLoweringDecisions::default(),
            lowered_constructor_inits: FxHashMap::default(),
        }
    }
}

impl<'a> TransformState<'a> {
    pub fn new(source_path: &Path, options: &TransformOptions) -> Self {
        let filename = source_path
            .file_stem() // omit file extension
            .map_or_else(|| String::from("unknown"), |name| name.to_string_lossy().to_string());

        Self {
            errors: vec![],
            filename,
            source_path: source_path.to_path_buf(),
            source_type: SourceType::default(),
            source_text: "",
            module: options.env.module,
            assumptions: options.assumptions,
            helper_loader: HelperLoaderStore::new(&options.helper_loader),
            module_imports: ModuleImportsStore::new(),
            var_declarations: VarDeclarationsStore::new(),
            statement_injector: StatementInjectorStore::new(),
            top_level_statements: TopLevelStatementsStore::new(),
            // Set by `init_class_lowering` once the program is known.
            class_transform: ClassTransform::default(),
            class_lowering_decisions: ClassLoweringDecisions::default(),
            lowered_constructor_inits: FxHashMap::default(),
        }
    }

    /// Decide class lowering for the program, before transformation starts.
    ///
    /// The decorator mode depends on the program as well as the options: standard decorators
    /// are only lowered in a program which contains decorators or auto-accessors.
    pub(crate) fn init_class_lowering(&mut self, env: &EnvOptions, decorator_mode: DecoratorMode) {
        self.class_transform = ClassTransform::new(env, decorator_mode);
        self.class_lowering_decisions =
            ClassLoweringDecisions::new(self.class_transform, decorator_mode);
    }

    /// Record the lowering of a class before its decorators or auto-accessors are rewritten.
    pub fn record_class_lowering(&mut self, class: &Class<'a>) {
        self.class_lowering_decisions.record(class);
    }

    /// The lowering of a class before its entry hook has run.
    pub fn class_lowering_before_entry(&self, class: &Class<'a>) -> ClassLowering {
        self.class_lowering_decisions.for_untransformed_class(class)
    }

    /// The lowering of a class which has already been entered.
    pub fn class_lowering_of(&self, scope_id: ScopeId) -> ClassLowering {
        self.class_lowering_decisions.get(scope_id)
    }

    /// Record statement indices where `ClassProperties` inserted instance initializers into an
    /// existing constructor body.
    pub fn record_lowered_constructor_inits(
        &mut self,
        constructor_scope_id: ScopeId,
        inits: LoweredConstructorInits,
    ) {
        self.lowered_constructor_inits.insert(constructor_scope_id, inits);
    }

    /// Take the recorded constructor initializer positions for `constructor_scope_id`, if any.
    pub fn take_lowered_constructor_inits(
        &mut self,
        constructor_scope_id: ScopeId,
    ) -> Option<LoweredConstructorInits> {
        self.lowered_constructor_inits.remove(&constructor_scope_id)
    }

    /// Whether all recorded constructor initializer entries have been consumed.
    pub fn has_no_lowered_constructor_inits(&self) -> bool {
        self.lowered_constructor_inits.is_empty()
    }

    pub fn take_errors(&mut self) -> Vec<OxcDiagnostic> {
        mem::take(&mut self.errors)
    }

    /// Add an Error
    pub fn error(&mut self, error: OxcDiagnostic) {
        self.errors.push(error);
    }
}
