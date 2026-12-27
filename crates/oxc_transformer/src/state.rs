use std::{
    mem,
    path::{Path, PathBuf},
};

use oxc_ast::ast::Class;
use oxc_diagnostics::OxcDiagnostic;
use oxc_span::SourceType;
use oxc_syntax::scope::ScopeId;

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

/// Parameter properties for a class whose constructor has not yet been visited.
/// Class-properties determines the insertion point before TypeScript uses it.
pub struct ParameterProperties {
    pub class_scope_id: ScopeId,
    pub start: usize,
    pub mode: ParameterPropertyMode,
    pub insertion_index: Option<usize>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ParameterPropertyMode {
    /// Assignment before instance field initializers.
    Assign,
    /// Define the property with its parameter value before other fields.
    Define,
    /// Declare an uninitialized field and assign the value in the constructor body.
    Native,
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
    /// Entered classes with TypeScript parameter properties.
    pub parameter_properties: Vec<ParameterProperties>,
    /// Recorded lowering decisions per class, shared by cooperating transforms.
    class_lowering_decisions: ClassLoweringDecisions,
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
            parameter_properties: Vec::new(),
            class_lowering_decisions: ClassLoweringDecisions::default(),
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
            parameter_properties: Vec::new(),
            class_lowering_decisions: ClassLoweringDecisions::default(),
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

    pub fn take_errors(&mut self) -> Vec<OxcDiagnostic> {
        mem::take(&mut self.errors)
    }

    /// Add an Error
    pub fn error(&mut self, error: OxcDiagnostic) {
        self.errors.push(error);
    }
}
