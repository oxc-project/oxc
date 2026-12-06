//! Port of `eslint-plugin-jsdoc`'s `exportParser.js`, which decides whether a node is
//! exported (ESM, CommonJS or `window`) for the `publicOnly` option.
//!
//! eslint-plugin-jsdoc builds a small symbol table from top-level statements and searches it.
//! The port keeps that behavior, including its limits (no real scopes).

use rustc_hash::FxHashMap;

use oxc_ast::{AstKind, ast::*};
use oxc_semantic::NodeId;
use oxc_syntax::node::GetNodeId;

use super::{
    comment::CommentSettings,
    estree::{Tree, Value},
};

#[derive(Debug, Clone, Copy)]
pub struct ExportOptions {
    pub ancestors_only: bool,
    pub esm: bool,
    pub init_module_exports: bool,
    pub init_window: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SymbolKind {
    Unknown,
    Object,
    Literal,
}

#[derive(Debug, Clone)]
enum SymbolValue {
    Node(NodeId),
    /// The value of a literal or of a non-computed property name. `None` when falsy.
    Literal(Option<String>),
}

#[derive(Debug, Clone)]
struct Symbol {
    kind: SymbolKind,
    value: Option<SymbolValue>,
    props: FxHashMap<String, Option<usize>>,
    special: bool,
    exported: bool,
}

impl Symbol {
    fn new() -> Self {
        Self {
            kind: SymbolKind::Unknown,
            value: None,
            props: FxHashMap::default(),
            special: false,
            exported: false,
        }
    }
}

/// The symbol table of one module.
pub struct Exports {
    symbols: Vec<Symbol>,
    globals: usize,
}

const GLOBALS: usize = 0;

impl Exports {
    fn new() -> Self {
        Self { symbols: vec![Symbol::new()], globals: GLOBALS }
    }

    fn alloc(&mut self, symbol: Symbol) -> usize {
        self.symbols.push(symbol);
        self.symbols.len() - 1
    }

    fn prop(&self, symbol: usize, name: &str) -> Option<usize> {
        self.symbols[symbol].props.get(name).copied().flatten()
    }

    fn object(&mut self, value: NodeId) -> usize {
        let prototype = self.alloc(Symbol { kind: SymbolKind::Object, ..Symbol::new() });
        let mut symbol = Symbol {
            kind: SymbolKind::Object,
            value: Some(SymbolValue::Node(value)),
            ..Symbol::new()
        };
        symbol.props.insert("prototype".to_string(), Some(prototype));
        self.alloc(symbol)
    }

    fn literal(&mut self, value: Option<String>) -> usize {
        self.alloc(Symbol {
            kind: SymbolKind::Literal,
            value: Some(SymbolValue::Literal(value)),
            ..Symbol::new()
        })
    }

    fn symbol_value(&self, symbol: Option<usize>) -> Option<String> {
        let symbol = &self.symbols[symbol?];
        if symbol.kind != SymbolKind::Literal {
            return None;
        }
        match &symbol.value {
            Some(SymbolValue::Literal(value)) => value.clone(),
            _ => None,
        }
    }

    fn create_block_symbol(
        &mut self,
        block: usize,
        name: String,
        value: Option<usize>,
        is_global: bool,
    ) {
        self.symbols[block].props.insert(name.clone(), value);
        if is_global
            && let Some(window) = self.prop(self.globals, "window")
            && self.symbols[window].special
        {
            self.symbols[window].props.insert(name, value);
        }
    }
}

struct Parser<'t, 'a, 'c> {
    tree: &'t Tree<'a, 'c>,
    opts: ExportOptions,
    exports: Exports,
}

impl<'a> Parser<'_, 'a, '_> {
    fn kind(&self, id: NodeId) -> AstKind<'a> {
        self.tree.kind(id)
    }

    fn estree(&self, id: NodeId) -> Option<NodeId> {
        match self.tree.path(id, &[]) {
            Value::Node(id) => Some(id),
            _ => None,
        }
    }

    fn child<T: GetNodeId>(&self, child: &T) -> Option<NodeId> {
        let id = child.node_id();
        if self.tree.is_estree_node(id) {
            return Some(id);
        }
        // Skip oxc-only wrappers such as parentheses.
        self.tree
            .nodes
            .iter()
            .skip(id.index() + 1)
            .find(|n| self.tree.is_estree_node(n.id()))
            .map(oxc_semantic::AstNode::id)
    }

    /// `getSymbol`
    fn get_symbol(&mut self, id: NodeId, simple_identifier: bool) -> Option<usize> {
        let id = self.estree(id)?;
        match self.kind(id) {
            AstKind::ArrowFunctionExpression(_)
            | AstKind::TSEnumDeclaration(_)
            | AstKind::TSInterfaceDeclaration(_)
            | AstKind::TSTypeAliasDeclaration(_) => Some(self.exports.object(id)),
            AstKind::Function(func)
                if matches!(
                    func.r#type,
                    FunctionType::FunctionDeclaration | FunctionType::FunctionExpression
                ) =>
            {
                Some(self.exports.object(id))
            }
            AstKind::Class(class) => match class.r#type {
                ClassType::ClassDeclaration => Some(self.exports.object(id)),
                ClassType::ClassExpression => {
                    let body = self.child(class.body.as_ref())?;
                    self.get_symbol(body, simple_identifier)
                }
            },
            AstKind::AssignmentExpression(assign) => {
                let left = self.child(&assign.left)?;
                let right = self.child(&assign.right);
                self.create_symbol(left, right, true)
            }
            AstKind::ClassBody(body) => {
                let mut symbol = Symbol { kind: SymbolKind::Object, ..Symbol::new() };
                for element in &body.body {
                    let (key, value) = match element {
                        ClassElement::MethodDefinition(method) => {
                            (&method.key, self.child(method.value.as_ref()))
                        }
                        ClassElement::PropertyDefinition(prop) => {
                            (&prop.key, prop.value.as_ref().and_then(|v| self.child(v)))
                        }
                        ClassElement::AccessorProperty(prop) => {
                            (&prop.key, prop.value.as_ref().and_then(|v| self.child(v)))
                        }
                        _ => continue,
                    };
                    let name = key_name(key);
                    let prop = self.exports.alloc(Symbol {
                        kind: SymbolKind::Object,
                        value: value.map(SymbolValue::Node),
                        ..Symbol::new()
                    });
                    symbol.props.insert(name, Some(prop));
                }
                symbol.value = self.tree.parent(id).map(SymbolValue::Node);
                Some(self.exports.alloc(symbol))
            }
            AstKind::IdentifierReference(_)
            | AstKind::IdentifierName(_)
            | AstKind::BindingIdentifier(_)
            | AstKind::PrivateIdentifier(_) => {
                let Value::Str(name) = self.tree.field(id, "name") else { return None };
                if simple_identifier {
                    return Some(self.exports.literal(Some(name.to_string())));
                }
                self.exports.prop(self.exports.globals, &name)
            }
            AstKind::StringLiteral(lit) => {
                let value = lit.value.display().to_string();
                Some(self.exports.literal((!value.is_empty()).then_some(value)))
            }
            AstKind::NumericLiteral(lit) => {
                Some(self.exports.literal(
                    (lit.value != 0.0 && !lit.value.is_nan()).then(|| lit.value.to_string()),
                ))
            }
            AstKind::BooleanLiteral(lit) => {
                Some(self.exports.literal(lit.value.then(|| "true".to_string())))
            }
            AstKind::NullLiteral(_) | AstKind::BigIntLiteral(_) | AstKind::RegExpLiteral(_) => {
                Some(self.exports.literal(None))
            }
            AstKind::StaticMemberExpression(_) | AstKind::ComputedMemberExpression(_) => {
                let (object, property, computed) = self.member_parts(id)?;
                let obj = self.get_symbol(object, false);
                let property_symbol = self.get_symbol(property, !computed);
                let property_value = self.exports.symbol_value(property_symbol)?;
                self.exports.prop(obj?, &property_value)
            }
            AstKind::ObjectExpression(object) => {
                let mut symbol = Symbol { kind: SymbolKind::Object, ..Symbol::new() };
                let mut entries = vec![];
                for prop in &object.properties {
                    let (key, value) = match prop {
                        ObjectPropertyKind::ObjectProperty(p) => (&p.key, self.child(&p.value)),
                        ObjectPropertyKind::MethodProperty(p) => {
                            (&p.key, self.child(p.value.as_ref()))
                        }
                        ObjectPropertyKind::SpreadProperty(_) => continue,
                    };
                    entries.push((key_name(key), value));
                }
                for (name, value) in entries {
                    if let Some(value) = value
                        && let Some(prop) = self.get_symbol(value, false)
                    {
                        symbol.props.insert(name, Some(prop));
                    }
                }
                Some(self.exports.alloc(symbol))
            }
            _ => None,
        }
    }

    fn member_parts(&self, id: NodeId) -> Option<(NodeId, NodeId, bool)> {
        match self.kind(id) {
            AstKind::StaticMemberExpression(member) => {
                Some((self.child(&member.object)?, self.child(&member.property)?, false))
            }
            AstKind::ComputedMemberExpression(member) => {
                Some((self.child(&member.object)?, self.child(&member.expression)?, true))
            }
            _ => None,
        }
    }

    /// `createSymbol`
    fn create_symbol(
        &mut self,
        id: NodeId,
        value: Option<NodeId>,
        is_global: bool,
    ) -> Option<usize> {
        let id = self.estree(id)?;
        let globals = self.exports.globals;
        match self.kind(id) {
            AstKind::Class(class) if class.r#type == ClassType::ClassDeclaration => {
                let ident = self.child(class.id.as_ref()?)?;
                self.create_symbol(ident, Some(id), false)
            }
            AstKind::Function(func) if func.r#type == FunctionType::FunctionDeclaration => {
                let ident = self.child(func.id.as_ref()?)?;
                self.create_symbol(ident, Some(id), false)
            }
            AstKind::TSEnumDeclaration(decl) => {
                let ident = self.child(&decl.id)?;
                self.create_symbol(ident, Some(id), false)
            }
            AstKind::TSInterfaceDeclaration(decl) => {
                let ident = self.child(&decl.id)?;
                self.create_symbol(ident, Some(id), false)
            }
            AstKind::TSTypeAliasDeclaration(decl) => {
                let ident = self.child(&decl.id)?;
                self.create_symbol(ident, Some(id), false)
            }
            AstKind::IdentifierReference(_) | AstKind::BindingIdentifier(_) => {
                let Value::Str(name) = self.tree.field(id, "name") else { return None };
                let name = name.to_string();
                if let Some(value) = value {
                    let value_symbol = self.get_symbol(value, false)?;
                    self.exports.create_block_symbol(
                        globals,
                        name.clone(),
                        Some(value_symbol),
                        is_global,
                    );
                    self.exports.prop(globals, &name)
                } else {
                    let symbol = self.exports.alloc(Symbol::new());
                    self.exports.create_block_symbol(
                        globals,
                        name.clone(),
                        Some(symbol),
                        is_global,
                    );
                    self.exports.prop(globals, &name)
                }
            }
            AstKind::StaticMemberExpression(_) | AstKind::ComputedMemberExpression(_) => {
                let (object, property, computed) = self.member_parts(id)?;
                let symbol = self.get_symbol(object, false);
                let property_symbol = self.get_symbol(property, !computed);
                let property_value = self.exports.symbol_value(property_symbol);
                let (Some(symbol), Some(property_value)) = (symbol, property_value) else {
                    return None;
                };
                let value_symbol = value.and_then(|value| self.get_symbol(value, false));
                self.exports.create_block_symbol(
                    symbol,
                    property_value.clone(),
                    value_symbol,
                    is_global,
                );
                self.exports.prop(symbol, &property_value)
            }
            _ => None,
        }
    }

    /// `initVariables`
    fn init_variables(&mut self, id: NodeId) {
        match self.kind(id) {
            AstKind::ExportDeclaration(export) => {
                if let Some(decl) = self.child(&export.declaration) {
                    self.init_variables(decl);
                }
            }
            AstKind::ExpressionStatement(stmt) => {
                if let Some(expr) = self.child(&stmt.expression) {
                    self.init_variables(expr);
                }
            }
            AstKind::Program(_) => {
                for child in self.tree.children(id).to_vec() {
                    self.init_variables(child);
                }
            }
            AstKind::VariableDeclaration(decl) => {
                let is_var = decl.kind == VariableDeclarationKind::Var;
                let ids: Vec<_> =
                    decl.declarations.iter().filter_map(|d| self.child(&d.id)).collect();
                for ident in ids {
                    let symbol = self.create_symbol(ident, None, false);
                    if self.opts.init_window
                        && is_var
                        && let Some(window) = self.exports.prop(self.exports.globals, "window")
                    {
                        let name = match self.tree.field(ident, "name") {
                            Value::Str(name) => name.to_string(),
                            _ => "undefined".to_string(),
                        };
                        self.exports.symbols[window].props.insert(name, symbol);
                    }
                }
            }
            _ => {}
        }
    }

    /// `mapVariables`
    fn map_variables(&mut self, id: NodeId, is_export: bool) -> bool {
        let globals = self.exports.globals;
        match self.kind(id) {
            AstKind::AssignmentExpression(assign) => {
                if let Some(left) = self.child(&assign.left) {
                    let right = self.child(&assign.right);
                    self.create_symbol(left, right, false);
                }
            }
            AstKind::Class(class) if class.r#type == ClassType::ClassDeclaration => {
                if let Some(ident) = class.id.as_ref().and_then(|i| self.child(i)) {
                    let body = self.child(class.body.as_ref());
                    self.create_symbol(ident, body, false);
                }
            }
            AstKind::ExportDefaultDeclaration(export) => {
                if let Some(decl) = self.child(&export.declaration)
                    && let Some(symbol) = self.create_symbol(decl, Some(decl), false)
                {
                    self.exports.symbols[symbol].exported = true;
                }
            }
            AstKind::ExportDeclaration(export) => {
                if let Some(decl) = self.child(&export.declaration) {
                    if matches!(self.kind(decl), AstKind::VariableDeclaration(_)) {
                        self.map_variables(decl, true);
                    } else if let Some(symbol) = self.create_symbol(decl, Some(decl), false) {
                        self.exports.symbols[symbol].exported = true;
                    }
                }
            }
            AstKind::ExportNamedDeclaration(_) | AstKind::ExportFromDeclaration(_) => {
                for specifier in self.tree.children(id).to_vec() {
                    if matches!(self.kind(specifier), AstKind::ExportSpecifier(_)) {
                        self.map_variables(specifier, false);
                    }
                }
            }
            AstKind::ExportSpecifier(specifier) => {
                if let Some(local) = self.child(&specifier.local)
                    && let Some(symbol) = self.get_symbol(local, false)
                {
                    self.exports.symbols[symbol].exported = true;
                }
            }
            AstKind::ExpressionStatement(stmt) => {
                if let Some(expr) = self.child(&stmt.expression) {
                    self.map_variables(expr, false);
                }
            }
            AstKind::Function(func) if func.r#type == FunctionType::FunctionDeclaration => {
                if let Some(ident) = func.id.as_ref().and_then(|i| self.child(i)) {
                    self.create_symbol(ident, Some(id), true);
                }
            }
            AstKind::TSTypeAliasDeclaration(decl) => {
                if let Some(ident) = self.child(&decl.id) {
                    self.create_symbol(ident, Some(id), true);
                }
            }
            AstKind::Program(_) => {
                if self.opts.ancestors_only {
                    return false;
                }
                for child in self.tree.children(id).to_vec() {
                    self.map_variables(child, false);
                }
            }
            AstKind::VariableDeclaration(decl) => {
                let is_global = self.opts.init_window
                    && decl.kind == VariableDeclarationKind::Var
                    && self.exports.prop(globals, "window").is_some();
                let pairs: Vec<_> = decl
                    .declarations
                    .iter()
                    .filter_map(|d| {
                        Some((self.child(&d.id)?, d.init.as_ref().and_then(|i| self.child(i))))
                    })
                    .collect();
                for (ident, init) in pairs {
                    let symbol = self.create_symbol(ident, init, is_global);
                    if let Some(symbol) = symbol
                        && is_export
                    {
                        self.exports.symbols[symbol].exported = true;
                    }
                }
            }
            _ => return false,
        }
        true
    }

    /// `parseRecursive`
    fn parse_recursive(&mut self, id: NodeId) -> bool {
        if let Some(parent) = self.tree.parent(id)
            && self.parse_recursive(parent)
        {
            return true;
        }
        self.map_variables(id, false)
    }

    /// `parse`
    fn parse(&mut self, program: NodeId, node: NodeId) {
        let globals = self.exports.globals;
        if self.opts.init_module_exports {
            let exports = self.exports.alloc(Symbol::new());
            let mut module = Symbol::new();
            module.props.insert("exports".to_string(), Some(exports));
            let module = self.exports.alloc(module);
            self.exports.symbols[globals].props.insert("module".to_string(), Some(module));
            self.exports.symbols[globals].props.insert("exports".to_string(), Some(exports));
        }
        if self.opts.init_window {
            let window = self.exports.alloc(Symbol { special: true, ..Symbol::new() });
            self.exports.symbols[globals].props.insert("window".to_string(), Some(window));
        }
        if self.opts.ancestors_only {
            self.parse_recursive(node);
        } else {
            self.init_variables(program);
            self.map_variables(program, false);
        }
    }
}

fn key_name(key: &PropertyKey) -> String {
    match key {
        PropertyKey::StaticIdentifier(ident) => ident.name.to_string(),
        PropertyKey::PrivateIdentifier(ident) => ident.name.to_string(),
        _ => "undefined".to_string(),
    }
}

impl Exports {
    /// `findNode` over symbols.
    fn find_in_symbols(&self, target: NodeId, symbol: usize, stack: &mut Vec<usize>) -> bool {
        if stack.contains(&symbol) {
            return false;
        }
        let entry = &self.symbols[symbol];
        if entry.kind == SymbolKind::Object
            && matches!(entry.value, Some(SymbolValue::Node(node)) if node == target)
        {
            return true;
        }
        stack.push(symbol);
        let found =
            entry.props.values().flatten().any(|child| self.find_in_symbols(target, *child, stack));
        stack.pop();
        found
    }

    /// `findExportedNode`
    fn find_exported_node(&self, tree: &Tree, target: NodeId) -> bool {
        self.symbols[self.globals].props.values().flatten().any(|symbol| {
            let symbol = &self.symbols[*symbol];
            symbol.exported
                && match symbol.value {
                    Some(SymbolValue::Node(node)) => {
                        node == target || find_in_ast(tree, target, node)
                    }
                    _ => false,
                }
        })
    }

    /// `isNodeExported`
    fn is_node_exported(&self, tree: &Tree, target: NodeId, opts: ExportOptions) -> bool {
        let globals = self.globals;
        if opts.init_module_exports
            && let Some(module) = self.prop(globals, "module")
            && let Some(exports) = self.prop(module, "exports")
            && self.find_in_symbols(target, exports, &mut vec![])
        {
            return true;
        }
        if opts.init_window
            && let Some(window) = self.prop(globals, "window")
            && self.find_in_symbols(target, window, &mut vec![])
        {
            return true;
        }
        opts.esm && self.find_exported_node(tree, target)
    }
}

/// `findNode` over AST nodes: eslint-plugin-jsdoc follows `body` fields of the exported value and
/// matches the function of a `MethodDefinition`.
fn find_in_ast(tree: &Tree, target: NodeId, id: NodeId) -> bool {
    if let AstKind::MethodDefinition(method) = tree.kind(id)
        && method.r#type == MethodDefinitionType::MethodDefinition
        && method.value.node_id() == target
    {
        return true;
    }
    match body_of(tree, id) {
        Some(Body::List) => tree.children(id).iter().any(|child| find_in_ast(tree, target, *child)),
        // eslint-plugin-jsdoc iterates every field of a single `body` node.
        Some(Body::Node(body)) => {
            tree.children(body).iter().any(|child| find_in_ast(tree, target, *child))
        }
        None => false,
    }
}

enum Body {
    /// The node's `body` field is an array of its children.
    List,
    /// The node's `body` field is a single node.
    Node(NodeId),
}

fn body_is_list(tree: &Tree, id: NodeId) -> bool {
    matches!(
        tree.kind(id),
        AstKind::Program(_)
            | AstKind::BlockStatement(_)
            | AstKind::FunctionBody(_)
            | AstKind::ClassBody(_)
            | AstKind::StaticBlock(_)
            | AstKind::TSModuleBlock(_)
            | AstKind::TSInterfaceBody(_)
    )
}

fn body_of(tree: &Tree, id: NodeId) -> Option<Body> {
    if body_is_list(tree, id) {
        return Some(Body::List);
    }
    let body = match tree.kind(id) {
        AstKind::Function(func) => func.body.as_ref()?.node_id(),
        AstKind::ArrowFunctionExpression(arrow) => arrow.body.node_id(),
        AstKind::Class(class) => class.body.node_id(),
        AstKind::ForStatement(stmt) => stmt.body.node_id(),
        AstKind::ForInStatement(stmt) => stmt.body.node_id(),
        AstKind::ForOfStatement(stmt) => stmt.body.node_id(),
        AstKind::WhileStatement(stmt) => stmt.body.node_id(),
        AstKind::DoWhileStatement(stmt) => stmt.body.node_id(),
        AstKind::LabeledStatement(stmt) => stmt.body.node_id(),
        AstKind::WithStatement(stmt) => stmt.body.node_id(),
        AstKind::CatchClause(clause) => clause.body.node_id(),
        AstKind::TSInterfaceDeclaration(decl) => decl.body.node_id(),
        AstKind::TSEnumDeclaration(decl) => decl.body.node_id(),
        _ => return None,
    };
    Some(Body::Node(body))
}

/// `isPrivate`
fn is_private(tree: &Tree, id: NodeId) -> bool {
    let accessibility_private =
        matches!(tree.kind(id), AstKind::MethodDefinition(_) | AstKind::PropertyDefinition(_))
            && tree.type_name(id) != "TSAbstractMethodDefinition"
            && tree.type_name(id) != "TSAbstractPropertyDefinition"
            && matches!(tree.field(id, "accessibility"), Value::Str(s) if s != "public");
    accessibility_private
        || matches!(tree.field(id, "key"), Value::Node(key) if tree.type_name(key) == "PrivateIdentifier")
}

fn is_export_type(name: &str) -> bool {
    matches!(name, "ExportDefaultDeclaration" | "ExportNamedDeclaration")
}

/// `getExportAncestor`
fn export_ancestor(tree: &Tree, id: NodeId) -> Option<NodeId> {
    let ignorable_if_deep = matches!(
        tree.type_name(id).as_ref(),
        "ArrowFunctionExpression" | "FunctionDeclaration" | "FunctionExpression"
    );
    let mut current = Some(id);
    let mut idx = 0;
    while let Some(node) = current {
        if idx >= 2 && ignorable_if_deep {
            break;
        }
        if is_export_type(&tree.type_name(node)) {
            return Some(node);
        }
        current = tree.parent(node);
        idx += 1;
    }
    None
}

/// `isExportByAncestor`
fn is_export_by_ancestor(tree: &Tree, id: NodeId) -> bool {
    if !matches!(
        tree.type_name(id).as_ref(),
        "ClassProperty"
            | "Method"
            | "PropertyDefinition"
            | "TSMethodSignature"
            | "TSPropertySignature"
    ) {
        return false;
    }
    let mut current = tree.parent(id);
    while let Some(node) = current {
        let name = tree.type_name(node);
        if is_export_type(&name) {
            return true;
        }
        if !matches!(
            name.as_ref(),
            "ClassBody"
                | "ClassDeclaration"
                | "ClassDefinition"
                | "ClassExpression"
                | "Program"
                | "TSInterfaceBody"
                | "TSInterfaceDeclaration"
                | "TSTypeAliasDeclaration"
                | "TSTypeLiteral"
                | "TSTypeParameterInstantiation"
                | "TSTypeReference"
        ) {
            return false;
        }
        current = tree.parent(node);
    }
    false
}

/// `isUncommentedExport`
pub fn is_uncommented_export(
    tree: &Tree,
    program: NodeId,
    id: NodeId,
    opts: ExportOptions,
    settings: CommentSettings,
    cache: &mut Option<Exports>,
) -> bool {
    if opts.esm {
        if is_private(tree, id) || tree.parent(id).is_some_and(|p| is_private(tree, p)) {
            return false;
        }
        if let Some(export) = export_ancestor(tree, id)
            && tree.find_jsdoc_comment(export, settings).is_none()
        {
            return true;
        }
        if is_export_by_ancestor(tree, id) && tree.find_jsdoc_comment(id, settings).is_none() {
            return true;
        }
    }
    if opts.ancestors_only {
        let mut parser = Parser { tree, opts, exports: Exports::new() };
        parser.parse(program, id);
        return parser.exports.is_node_exported(tree, id, opts);
    }
    if cache.is_none() {
        let mut parser = Parser { tree, opts, exports: Exports::new() };
        parser.parse(program, id);
        *cache = Some(parser.exports);
    }
    cache.as_ref().is_some_and(|exports| exports.is_node_exported(tree, id, opts))
}
