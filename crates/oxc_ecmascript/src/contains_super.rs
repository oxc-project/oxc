use oxc_ast::ast::{
    AccessorProperty, Expression, Function, PropertyDefinition, StaticBlock, Super,
};
use oxc_ast_visit::{Visit, walk};
use oxc_syntax::scope::ScopeFlags;

/// Whether a method's parameters or body use `super` (a `SuperProperty` or `SuperCall`) bound to
/// the method itself.
///
/// Follows [`Contains`](https://tc39.es/ecma262/#sec-static-semantics-contains): nested
/// non-arrow functions, class field initializers and class static blocks have their own `super`
/// and are skipped, but arrow functions, class heritage, decorators and computed keys of nested
/// classes and object literals are searched, because they see the outer `super`.
///
/// This is what decides whether a method can be moved to another object, or rewritten to a
/// function expression, without changing its `[[HomeObject]]`.
pub trait ContainsSuper {
    fn contains_super(&self) -> bool;
}

impl ContainsSuper for Function<'_> {
    fn contains_super(&self) -> bool {
        let mut finder = SuperFinder { found: false };
        finder.visit_formal_parameters(&self.params);
        if let Some(body) = &self.body {
            finder.visit_function_body(body);
        }
        finder.found
    }
}

struct SuperFinder {
    found: bool,
}

impl<'a> Visit<'a> for SuperFinder {
    // Stop walking once `super` is found.
    fn visit_expression(&mut self, it: &Expression<'a>) {
        if !self.found {
            walk::walk_expression(self, it);
        }
    }

    // A nested non-arrow function has its own `[[HomeObject]]`, so its `super` isn't ours.
    // A method's computed key is visited by the parent node, not here.
    fn visit_function(&mut self, _it: &Function<'a>, _flags: ScopeFlags) {}

    // A field initializer runs with the class as its home object, so skip the value but keep
    // the decorators and computed key, which see the outer `super`.
    fn visit_property_definition(&mut self, it: &PropertyDefinition<'a>) {
        self.visit_decorators(&it.decorators);
        self.visit_property_key(&it.key);
    }

    // An accessor's initializer also runs with the class as its home object; keep the
    // decorators and computed key, which see the outer `super`.
    fn visit_accessor_property(&mut self, it: &AccessorProperty<'a>) {
        self.visit_decorators(&it.decorators);
        self.visit_property_key(&it.key);
    }

    // A static block has its own home object.
    fn visit_static_block(&mut self, _it: &StaticBlock<'a>) {}

    // Found.
    fn visit_super(&mut self, _it: &Super) {
        self.found = true;
    }
}
