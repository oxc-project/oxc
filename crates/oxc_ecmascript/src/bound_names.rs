use oxc_allocator::RowContext;
use oxc_ast::ast::{
    ArrayPattern, ArrayPatternElement, AssignmentPattern, BindingIdentifier, BindingPattern,
    BindingRestElement, Class, Declaration, ExportDeclaration, FormalParameter, FormalParameters,
    Function, ImportDeclaration, ModuleDeclaration, ObjectPattern, VariableDeclaration,
};

/// [`BoundName`](https://tc39.es/ecma262/#sec-static-semantics-boundnames)
pub trait BoundName<'a> {
    fn bound_name<F: FnMut(&BindingIdentifier<'a>)>(&self, f: &mut F);
}

pub trait BoundNames<'a> {
    fn bound_names<F: FnMut(&BindingIdentifier<'a>)>(&self, f: &mut F) {
        self.bound_names_in(RowContext::default(), f);
    }

    /// Visit bindings using the same arena throughout nested patterns.
    fn bound_names_in<F: FnMut(&BindingIdentifier<'a>)>(&self, rows: RowContext<'_>, f: &mut F);
}

impl<'a> BoundNames<'a> for BindingPattern<'a> {
    fn bound_names_in<F: FnMut(&BindingIdentifier<'a>)>(&self, rows: RowContext<'_>, f: &mut F) {
        match &self {
            BindingPattern::BindingIdentifier(ident) => rows.read(ident).bound_names_in(rows, f),
            BindingPattern::ArrayPattern(array) => rows.read(array).bound_names_in(rows, f),
            BindingPattern::ObjectPattern(object) => rows.read(object).bound_names_in(rows, f),
            BindingPattern::AssignmentPattern(assignment) => {
                rows.read(assignment).bound_names_in(rows, f);
            }
        }
    }
}

impl<'a> BoundNames<'a> for BindingIdentifier<'a> {
    fn bound_names_in<F: FnMut(&Self)>(&self, _rows: RowContext<'_>, f: &mut F) {
        f(self);
    }
}

impl<'a> BoundNames<'a> for ArrayPattern<'a> {
    fn bound_names_in<F: FnMut(&BindingIdentifier<'a>)>(&self, rows: RowContext<'_>, f: &mut F) {
        for elem in self.elements.iter().filter_map(ArrayPatternElement::as_binding_pattern) {
            elem.bound_names_in(rows, f);
        }
        if let Some(rest) = &self.rest {
            rows.read(rest).bound_names_in(rows, f);
        }
    }
}

impl<'a> BoundNames<'a> for ObjectPattern<'a> {
    fn bound_names_in<F: FnMut(&BindingIdentifier<'a>)>(&self, rows: RowContext<'_>, f: &mut F) {
        for p in &self.properties {
            p.value.bound_names_in(rows, f);
        }
        if let Some(rest) = &self.rest {
            rows.read(rest).bound_names_in(rows, f);
        }
    }
}

impl<'a> BoundNames<'a> for AssignmentPattern<'a> {
    fn bound_names_in<F: FnMut(&BindingIdentifier<'a>)>(&self, rows: RowContext<'_>, f: &mut F) {
        self.left.bound_names_in(rows, f);
    }
}

impl<'a> BoundNames<'a> for BindingRestElement<'a> {
    fn bound_names_in<F: FnMut(&BindingIdentifier<'a>)>(&self, rows: RowContext<'_>, f: &mut F) {
        self.argument.bound_names_in(rows, f);
    }
}

impl<'a> BoundNames<'a> for FormalParameters<'a> {
    fn bound_names_in<F: FnMut(&BindingIdentifier<'a>)>(&self, rows: RowContext<'_>, f: &mut F) {
        for item in &self.items {
            item.bound_names_in(rows, f);
        }
        if let Some(rest) = &self.rest {
            rows.read(rest).rest.argument.bound_names_in(rows, f);
        }
    }
}

impl<'a> BoundNames<'a> for Declaration<'a> {
    fn bound_names_in<F: FnMut(&BindingIdentifier<'a>)>(&self, rows: RowContext<'_>, f: &mut F) {
        match self {
            Declaration::VariableDeclaration(decl) => rows.read(decl).bound_names_in(rows, f),
            Declaration::FunctionDeclaration(func) => rows.read(func).bound_names_in(rows, f),
            Declaration::ClassDeclaration(decl) => rows.read(decl).bound_names_in(rows, f),
            _ => {}
        }
    }
}

impl<'a> BoundNames<'a> for VariableDeclaration<'a> {
    fn bound_names_in<F: FnMut(&BindingIdentifier<'a>)>(&self, rows: RowContext<'_>, f: &mut F) {
        for declarator in &self.declarations {
            declarator.id.bound_names_in(rows, f);
        }
    }
}

impl<'a> BoundName<'a> for Function<'a> {
    fn bound_name<F: FnMut(&BindingIdentifier<'a>)>(&self, f: &mut F) {
        if let Some(ident) = &self.id {
            f(ident);
        }
    }
}

impl<'a> BoundNames<'a> for Function<'a> {
    fn bound_names_in<F: FnMut(&BindingIdentifier<'a>)>(&self, _rows: RowContext<'_>, f: &mut F) {
        self.bound_name(f);
    }
}

impl<'a> BoundName<'a> for Class<'a> {
    fn bound_name<F: FnMut(&BindingIdentifier<'a>)>(&self, f: &mut F) {
        if let Some(ident) = &self.id {
            f(ident);
        }
    }
}

impl<'a> BoundNames<'a> for Class<'a> {
    fn bound_names_in<F: FnMut(&BindingIdentifier<'a>)>(&self, _rows: RowContext<'_>, f: &mut F) {
        self.bound_name(f);
    }
}

impl<'a> BoundNames<'a> for FormalParameter<'a> {
    fn bound_names_in<F: FnMut(&BindingIdentifier<'a>)>(&self, rows: RowContext<'_>, f: &mut F) {
        self.pattern.bound_names_in(rows, f);
    }
}

impl<'a> BoundNames<'a> for ModuleDeclaration<'a> {
    fn bound_names_in<F: FnMut(&BindingIdentifier<'a>)>(&self, rows: RowContext<'_>, f: &mut F) {
        match self {
            ModuleDeclaration::ImportDeclaration(decl) => rows.read(decl).bound_names_in(rows, f),
            ModuleDeclaration::ExportDeclaration(decl) => rows.read(decl).bound_names_in(rows, f),
            _ => {}
        }
    }
}

impl<'a> BoundNames<'a> for ImportDeclaration<'a> {
    fn bound_names_in<F: FnMut(&BindingIdentifier<'a>)>(&self, _rows: RowContext<'_>, f: &mut F) {
        if let Some(specifiers) = &self.specifiers {
            for specifier in specifiers {
                f(specifier.local());
            }
        }
    }
}

impl<'a> BoundNames<'a> for ExportDeclaration<'a> {
    fn bound_names_in<F: FnMut(&BindingIdentifier<'a>)>(&self, rows: RowContext<'_>, f: &mut F) {
        self.declaration.bound_names_in(rows, f);
    }
}
