use oxc_allocator::{Allocator, BitSet};

use oxc_ast::{AstKind, ast::*};
use oxc_semantic::{AstNode, AstNodes, ReferenceId, Scoping, SymbolId};

#[derive(Debug, Clone, Copy, Default)]
pub struct MangleOptionsKeepNames {
    /// Preserve `name` property for functions.
    ///
    /// Default `false`
    pub function: bool,

    /// Preserve `name` property for classes.
    ///
    /// Default `false`
    pub class: bool,
}

impl MangleOptionsKeepNames {
    pub fn all_false() -> Self {
        Self { function: false, class: false }
    }

    pub fn all_true() -> Self {
        Self { function: true, class: true }
    }
}

impl From<bool> for MangleOptionsKeepNames {
    fn from(keep_names: bool) -> Self {
        if keep_names { Self::all_true() } else { Self::all_false() }
    }
}

pub fn collect_name_symbols<'a>(
    options: MangleOptionsKeepNames,
    allocator: &'a Allocator,
    scoping: &Scoping,
    ast_nodes: &AstNodes,
) -> BitSet<'a> {
    let collector = NameSymbolCollector::new(options, allocator, scoping, ast_nodes);
    collector.collect()
}

/// Collects symbols that are used to set `name` properties of functions and classes.
struct NameSymbolCollector<'a, 'b, 't> {
    options: MangleOptionsKeepNames,
    scoping: &'b Scoping,
    ast_nodes: &'b AstNodes<'a>,
    allocator: &'t Allocator,
}

impl<'a, 'b: 'a, 't> NameSymbolCollector<'a, 'b, 't> {
    fn new(
        options: MangleOptionsKeepNames,
        allocator: &'t Allocator,
        scoping: &'b Scoping,
        ast_nodes: &'b AstNodes<'a>,
    ) -> Self {
        Self { options, scoping, ast_nodes, allocator }
    }

    fn collect(self) -> BitSet<'t> {
        let mut symbol_ids = BitSet::new_in(self.scoping.symbols_len(), self.allocator);
        self.scoping
            .symbol_ids()
            .filter(|symbol_id| {
                let decl_node =
                    self.ast_nodes.get_node(self.scoping.symbol_declaration(*symbol_id));
                self.is_name_set_declare_node(decl_node, *symbol_id)
                    || self.has_name_set_reference_node(*symbol_id)
            })
            .for_each(|symbol_id| symbol_ids.set_bit(symbol_id.index()));
        // A redeclaration can also name the function: `var foo; var foo = function () {}`.
        // Few symbols are redeclared, so check them here instead of looking up redeclarations
        // for every symbol above. The first entry is the declaration already checked above.
        for (symbol_id, redeclarations) in self.scoping.redeclared_symbols() {
            if !symbol_ids.has_bit(symbol_id.index())
                && redeclarations.iter().skip(1).any(|redeclaration| {
                    let decl_node = self.ast_nodes.get_node(redeclaration.declaration);
                    self.is_name_set_declare_node(decl_node, symbol_id)
                })
            {
                symbol_ids.set_bit(symbol_id.index());
            }
        }
        symbol_ids
    }

    fn has_name_set_reference_node(&self, symbol_id: SymbolId) -> bool {
        self.scoping
            .get_resolved_reference_ids(symbol_id)
            .iter()
            .any(|&reference_id| self.is_name_set_reference_node(reference_id))
    }

    fn is_name_set_declare_node(&self, node: &'a AstNode, symbol_id: SymbolId) -> bool {
        match node.kind() {
            AstKind::Function(function) => {
                self.options.function
                    && function.id.as_ref().is_some_and(|id| id.symbol_id() == symbol_id)
            }
            AstKind::Class(cls) => {
                self.options.class && cls.id.as_ref().is_some_and(|id| id.symbol_id() == symbol_id)
            }
            AstKind::VariableDeclarator(decl) => {
                self.is_name_set_binding_pattern(&decl.id, decl.init.as_ref(), symbol_id)
            }
            // function foo(bar = function() {}) {}, function foo({ bar = function() {} }) {}
            AstKind::FormalParameter(param) => self.is_name_set_binding_pattern(
                &param.pattern,
                param.initializer.as_deref(),
                symbol_id,
            ),
            // function foo(...[bar = function() {}]) {}
            AstKind::FormalParameterRest(param) => {
                self.is_name_set_binding_pattern(&param.rest.argument, None, symbol_id)
            }
            // try {} catch ({ foo = function() {} }) {}
            AstKind::CatchParameter(param) => {
                self.is_name_set_binding_pattern(&param.pattern, None, symbol_id)
            }
            _ => false,
        }
    }

    /// Whether the binding of `symbol_id` in `pattern` gets its value from an anonymous function or
    /// class, either from `init` (the initializer of the whole pattern) or from a default value
    /// inside the pattern.
    #[expect(clippy::inline_always, reason = "per-symbol hot path in `collect`")]
    #[inline(always)]
    fn is_name_set_binding_pattern(
        &self,
        pattern: &'a BindingPattern<'a>,
        init: Option<&Expression<'a>>,
        symbol_id: SymbolId,
    ) -> bool {
        if let BindingPattern::BindingIdentifier(id) = pattern {
            return init.is_some_and(|init| {
                id.symbol_id() == symbol_id && self.is_expression_whose_name_needs_to_be_kept(init)
            });
        }
        Self::find_assign_binding_pattern_kind_of_specific_symbol(pattern, symbol_id).is_some_and(
            |assign_pattern| self.is_expression_whose_name_needs_to_be_kept(&assign_pattern.right),
        )
    }

    fn is_name_set_reference_node(&self, reference_id: ReferenceId) -> bool {
        let node_id = self.scoping.get_reference(reference_id).node_id();
        let parent_node_id = self.ast_nodes.parent_id(node_id);
        match self.ast_nodes.kind(parent_node_id) {
            // Check for direct assignment: foo = function() {}
            AstKind::AssignmentExpression(assign_expr) => {
                Self::is_assignment_target_id_of_specific_reference(&assign_expr.left, reference_id)
                    && self.is_expression_whose_name_needs_to_be_kept(&assign_expr.right)
            }
            // Check for assignments within assignment targets with defaults: [foo = function() {}] = []
            AstKind::AssignmentTargetWithDefault(assign_target) => {
                Self::is_assignment_target_id_of_specific_reference(
                    &assign_target.binding,
                    reference_id,
                ) && self.is_expression_whose_name_needs_to_be_kept(&assign_target.init)
            }
            AstKind::IdentifierReference(_)
            | AstKind::TSAsExpression(_)
            | AstKind::TSSatisfiesExpression(_)
            | AstKind::TSNonNullExpression(_)
            | AstKind::TSTypeAssertion(_)
            | AstKind::ComputedMemberExpression(_)
            | AstKind::PrivateFieldExpression(_)
            | AstKind::StaticMemberExpression(_) => {
                let grand_parent_node_kind = self.ast_nodes.parent_kind(parent_node_id);

                match grand_parent_node_kind {
                    AstKind::AssignmentExpression(assign_expr) => {
                        Self::is_assignment_target_id_of_specific_reference(
                            &assign_expr.left,
                            reference_id,
                        ) && self.is_expression_whose_name_needs_to_be_kept(&assign_expr.right)
                    }
                    AstKind::AssignmentTargetWithDefault(assign_target) => {
                        Self::is_assignment_target_id_of_specific_reference(
                            &assign_target.binding,
                            reference_id,
                        ) && self.is_expression_whose_name_needs_to_be_kept(&assign_target.init)
                    }
                    _ => false,
                }
            }
            AstKind::AssignmentTargetPropertyIdentifier(ident) => {
                if ident.binding.reference_id() == reference_id {
                    return ident
                        .init
                        .as_ref()
                        .is_some_and(|init| self.is_expression_whose_name_needs_to_be_kept(init));
                }
                false
            }
            _ => false,
        }
    }

    fn find_assign_binding_pattern_kind_of_specific_symbol(
        kind: &'a BindingPattern,
        symbol_id: SymbolId,
    ) -> Option<&'a AssignmentPattern<'a>> {
        match kind {
            BindingPattern::BindingIdentifier(_) => None,
            BindingPattern::ObjectPattern(object_pattern) => {
                object_pattern.properties.iter().find_map(|property| {
                    Self::find_assign_binding_pattern_kind_of_specific_symbol(
                        &property.value,
                        symbol_id,
                    )
                })
            }
            BindingPattern::ArrayPattern(array_pattern) => {
                array_pattern
                    .elements
                    .iter()
                    .filter_map(ArrayPatternElement::as_binding_pattern)
                    .find_map(|binding| {
                        Self::find_assign_binding_pattern_kind_of_specific_symbol(
                            binding, symbol_id,
                        )
                    })
                    // [...[foo = function() {}]]
                    .or_else(|| {
                        array_pattern.rest.as_ref().and_then(|rest| {
                            Self::find_assign_binding_pattern_kind_of_specific_symbol(
                                &rest.argument,
                                symbol_id,
                            )
                        })
                    })
            }
            BindingPattern::AssignmentPattern(assign_pattern) => {
                if Self::is_binding_id_of_specific_symbol(&assign_pattern.left, symbol_id) {
                    return Some(assign_pattern);
                }
                Self::find_assign_binding_pattern_kind_of_specific_symbol(
                    &assign_pattern.left,
                    symbol_id,
                )
            }
        }
    }

    fn is_binding_id_of_specific_symbol(
        pattern_kind: &BindingPattern,
        symbol_id: SymbolId,
    ) -> bool {
        if let BindingPattern::BindingIdentifier(id) = pattern_kind {
            id.symbol_id() == symbol_id
        } else {
            false
        }
    }

    fn is_assignment_target_id_of_specific_reference(
        target_kind: &AssignmentTarget,
        reference_id: ReferenceId,
    ) -> bool {
        if let AssignmentTarget::AssignmentTargetIdentifier(id) = target_kind {
            id.reference_id() == reference_id
        } else {
            false
        }
    }

    fn is_expression_whose_name_needs_to_be_kept(&self, expr: &Expression) -> bool {
        let is_anonymous = expr.is_anonymous_function_definition();
        if !is_anonymous {
            return false;
        }

        if self.options.class && self.options.function {
            return true;
        }

        let is_class = matches!(expr.without_parentheses(), Expression::ClassExpression(_));
        (self.options.class && is_class) || (self.options.function && !is_class)
    }
}

#[cfg(test)]
mod test {
    use oxc_allocator::Allocator;
    use oxc_parser::Parser;
    use oxc_semantic::{SemanticBuilder, SymbolId};
    use oxc_span::SourceType;
    use rustc_hash::FxHashSet;

    use super::{MangleOptionsKeepNames, collect_name_symbols};

    fn collect(opts: MangleOptionsKeepNames, source_text: &str) -> FxHashSet<String> {
        let allocator = Allocator::default();
        let ret = Parser::new(&allocator, source_text, SourceType::mjs()).parse();
        assert!(!ret.fatal_error, "{source_text}");
        assert!(ret.diagnostics.is_empty(), "{source_text}");
        let ret = SemanticBuilder::new().with_build_nodes(true).build(&ret.program);
        assert!(ret.diagnostics.is_empty(), "{source_text}");
        let semantic = ret.semantic;
        let symbols = collect_name_symbols(opts, &allocator, semantic.scoping(), semantic.nodes());
        symbols
            .ones()
            .map(|symbol_id| {
                semantic.scoping().symbol_name(SymbolId::from_usize(symbol_id)).to_string()
            })
            .collect()
    }

    fn data(s: &str) -> FxHashSet<String> {
        FxHashSet::from_iter([s.to_string()])
    }

    fn function_only() -> MangleOptionsKeepNames {
        MangleOptionsKeepNames { function: true, class: false }
    }

    fn class_only() -> MangleOptionsKeepNames {
        MangleOptionsKeepNames { function: false, class: true }
    }

    #[test]
    fn test_declarations() {
        assert_eq!(collect(function_only(), "function foo() {}"), data("foo"));
        assert_eq!(collect(class_only(), "class Foo {}"), data("Foo"));
    }

    #[test]
    fn test_simple_declare_init() {
        assert_eq!(collect(function_only(), "var foo = function() {}"), data("foo"));
        assert_eq!(collect(function_only(), "var foo = (function() {})"), data("foo"));
        assert_eq!(collect(function_only(), "var foo = () => {}"), data("foo"));
        assert_eq!(collect(function_only(), "var foo = (() => {})"), data("foo"));
        assert_eq!(collect(class_only(), "var Foo = class {}"), data("Foo"));
        assert_eq!(collect(class_only(), "var Foo = (class {})"), data("Foo"));
    }

    #[test]
    fn test_simple_assign() {
        assert_eq!(collect(function_only(), "var foo; foo = function() {}"), data("foo"));
        assert_eq!(collect(function_only(), "var foo; foo = () => {}"), data("foo"));
        assert_eq!(collect(class_only(), "var Foo; Foo = class {}"), data("Foo"));

        assert_eq!(collect(function_only(), "var foo; foo ||= function() {}"), data("foo"));
        assert_eq!(collect(function_only(), "var foo = 1; foo &&= function() {}"), data("foo"));
        assert_eq!(collect(function_only(), "var foo; foo ??= function() {}"), data("foo"));
    }

    #[test]
    fn test_default_declarations() {
        assert_eq!(collect(function_only(), "var [foo = function() {}] = []"), data("foo"));
        assert_eq!(collect(function_only(), "var [foo = () => {}] = []"), data("foo"));
        assert_eq!(collect(class_only(), "var [Foo = class {}] = []"), data("Foo"));
        assert_eq!(collect(function_only(), "var { foo = function() {} } = {}"), data("foo"));
        assert_eq!(collect(function_only(), "var [...[foo = function() {}]] = []"), data("foo"));
        assert_eq!(collect(class_only(), "var [...{ 0: Foo = class {} }] = []"), data("Foo"));
    }

    #[test]
    fn test_parameters() {
        assert_eq!(collect(function_only(), "(function(foo = function() {}) {})"), data("foo"));
        assert_eq!(collect(function_only(), "((foo = (() => {})) => {})"), data("foo"));
        assert_eq!(collect(class_only(), "(function(Foo = class {}) {})"), data("Foo"));
        assert_eq!(collect(function_only(), "(function({ foo = function() {} }) {})"), data("foo"));
        assert_eq!(collect(function_only(), "(function({ bar: foo = () => {} }) {})"), data("foo"));
        assert_eq!(collect(function_only(), "(function([foo = () => {}]) {})"), data("foo"));
        assert_eq!(
            collect(function_only(), "(function({ a: [{ foo = () => {} }] }) {})"),
            data("foo")
        );
        assert_eq!(collect(function_only(), "(function(...[foo = () => {}]) {})"), data("foo"));
        assert_eq!(collect(class_only(), "(function(...{ 0: Foo = class {} }) {})"), data("Foo"));
        assert_eq!(collect(function_only(), "({ m(foo = function() {}) {} })"), data("foo"));
        assert_eq!(collect(function_only(), "({ set s(foo = function() {}) {} })"), data("foo"));
        assert_eq!(collect(function_only(), "(function(bar, foo = () => {}) {})"), data("foo"));
    }

    #[test]
    fn test_catch_parameters() {
        assert_eq!(
            collect(function_only(), "try {} catch ({ foo = function() {} }) {}"),
            data("foo")
        );
        assert_eq!(collect(function_only(), "try {} catch ([foo = () => {}]) {}"), data("foo"));
        assert_eq!(collect(class_only(), "try {} catch ([Foo = class {}]) {}"), data("Foo"));
    }

    #[test]
    fn test_no_name_set() {
        let none = FxHashSet::default();
        assert_eq!(collect(function_only(), "(function(foo = 1, bar) {})"), none);
        assert_eq!(collect(function_only(), "(function(foo = (0, function() {})) {})"), none);
        assert_eq!(collect(class_only(), "(function(foo = function() {}) {})"), none);
        assert_eq!(collect(function_only(), "(function(Foo = class {}) {})"), none);
        assert_eq!(collect(function_only(), "(function(...foo) {})"), none);
        assert_eq!(collect(function_only(), "try {} catch (foo) {}"), none);
        assert_eq!(collect(function_only(), "try {} catch ({ foo = 1 }) {}"), none);
    }

    #[test]
    fn test_default_assign() {
        assert_eq!(collect(function_only(), "var foo; [foo = function() {}] = []"), data("foo"));
        assert_eq!(collect(function_only(), "var foo; [foo = () => {}] = []"), data("foo"));
        assert_eq!(collect(class_only(), "var Foo; [Foo = class {}] = []"), data("Foo"));
        assert_eq!(
            collect(function_only(), "var foo; ({ foo = function() {} } = {})"),
            data("foo")
        );
    }

    #[test]
    fn test_for_in_declaration() {
        assert_eq!(collect(function_only(), "for (var foo = function() {} in []) {}"), data("foo"));
        assert_eq!(collect(function_only(), "for (var foo = () => {} in []) {}"), data("foo"));
        assert_eq!(collect(class_only(), "for (var Foo = class {} in []) {}"), data("Foo"));
    }
}
