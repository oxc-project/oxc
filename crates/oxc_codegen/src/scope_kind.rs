//! What codegen tells the source map scope collector about the nodes it prints.
//!
//! These are defined without the `sourcemap` feature so that printing code does not need to be
//! feature-gated.

/// What a printed node is, for the `kind` of its original scope and whether it is a stack frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScopeKind {
    Script,
    Module,
    Function,
    StaticBlock,
    Block,
}

#[cfg_attr(not(feature = "sourcemap"), expect(dead_code))]
impl ScopeKind {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Script => "Script",
            Self::Module => "Module",
            Self::Function => "Function",
            Self::StaticBlock | Self::Block => "Block",
        }
    }

    pub(crate) fn is_program(self) -> bool {
        matches!(self, Self::Script | Self::Module)
    }

    /// Whether `var` declarations inside it are scoped to it.
    pub(crate) fn is_var_scope(self) -> bool {
        !matches!(self, Self::Block)
    }

    /// Whether running it adds a frame to the call stack.
    pub(crate) fn is_stack_frame(self) -> bool {
        matches!(self, Self::Function | Self::StaticBlock)
    }
}

/// Which scope a binding identifier that is being printed declares a variable in.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum BindingTarget {
    /// The identifier does not declare a variable that should be recorded.
    #[default]
    None,
    /// The nearest scope that `var` declarations are scoped to.
    Var,
    /// The innermost scope.
    Lexical,
    /// The scope enclosing the innermost one, for the name of a function declaration, which is
    /// printed after its own scope is entered.
    Enclosing,
}
