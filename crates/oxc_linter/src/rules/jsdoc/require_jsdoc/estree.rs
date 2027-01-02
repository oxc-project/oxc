//! An ESTree-shaped view of the oxc AST.
//!
//! `eslint-plugin-jsdoc` walks ESTree nodes, matches them with esquery selectors and finds
//! comments with ESLint token APIs. This module gives the rule the same view: ESTree node
//! type names, ESTree parents (skipping oxc-only wrapper nodes), field access for selector
//! attributes, siblings, and the comment lookup of `@es-joy/jsdoccomment`.

use std::{borrow::Cow, cell::OnceCell};

use oxc_ast::{AstKind, Comment, ast::*};
use oxc_semantic::{AstNodes, NodeId};
use oxc_span::{GetSpan, Span};
use oxc_syntax::node::GetNodeId;

/// A value read from an ESTree node field.
#[derive(Debug, Clone)]
pub enum Value<'s> {
    Node(NodeId),
    Str(Cow<'s, str>),
    Bool(bool),
    Null,
    Undefined,
}

impl Value<'_> {
    /// The value as JavaScript's template literal would print it.
    pub fn to_js_string(&self) -> Cow<'_, str> {
        match self {
            Value::Node(_) => Cow::Borrowed("[object Object]"),
            Value::Str(s) => Cow::Borrowed(s.as_ref()),
            Value::Bool(true) => Cow::Borrowed("true"),
            Value::Bool(false) => Cow::Borrowed("false"),
            Value::Null => Cow::Borrowed("null"),
            Value::Undefined => Cow::Borrowed("undefined"),
        }
    }
}

pub struct Tree<'a, 'c> {
    pub nodes: &'c AstNodes<'a>,
    pub source_text: &'a str,
    comments: &'c [Comment],
    /// ESTree children of each node, in source order. Built on first use.
    children: OnceCell<Vec<Vec<NodeId>>>,
    /// Start offset of each line. Built on first use.
    line_starts: OnceCell<Vec<u32>>,
}

/// One token before a position: a comment, a `(` punctuator, or anything else.
#[derive(Debug, Clone, Copy)]
pub enum TokenBefore<'c> {
    Comment(&'c Comment),
    OpenParen(u32),
    Other,
}

impl<'a, 'c> Tree<'a, 'c> {
    pub fn new(nodes: &'c AstNodes<'a>, source_text: &'a str, comments: &'c [Comment]) -> Self {
        Self {
            nodes,
            source_text,
            comments,
            children: OnceCell::new(),
            line_starts: OnceCell::new(),
        }
    }

    fn compute_children(&self) -> Vec<Vec<NodeId>> {
        let mut children = vec![Vec::new(); self.nodes.len()];
        for node in self.nodes.iter() {
            if let Some(parent) = self.parent(node.id()) {
                children[parent.index()].push(node.id());
            }
        }
        for list in &mut children {
            list.sort_by_key(|id| self.nodes.kind(*id).span().start);
        }
        children
    }

    fn line_starts(&self) -> &[u32] {
        self.line_starts.get_or_init(|| {
            let mut line_starts = vec![0];
            for (i, b) in self.source_text.bytes().enumerate() {
                if b == b'\n' {
                    line_starts.push(u32::try_from(i + 1).unwrap_or(u32::MAX));
                }
            }
            line_starts
        })
    }

    pub fn kind(&self, id: NodeId) -> AstKind<'a> {
        self.nodes.kind(id)
    }

    pub fn span(&self, id: NodeId) -> Span {
        self.nodes.kind(id).span()
    }

    /// The ESTree parent, skipping oxc-only wrapper nodes. `None` for `Program` and for
    /// wrapper nodes themselves.
    pub fn parent(&self, id: NodeId) -> Option<NodeId> {
        let kind = self.nodes.kind(id);
        if matches!(kind, AstKind::Program(_)) || is_transparent(kind) {
            return None;
        }
        let mut parent = self.nodes.parent_id(id);
        loop {
            let kind = self.nodes.kind(parent);
            if matches!(kind, AstKind::Program(_)) || !is_transparent(kind) {
                return Some(parent);
            }
            parent = self.nodes.parent_id(parent);
        }
    }

    pub fn children(&self, id: NodeId) -> &[NodeId] {
        &self.children.get_or_init(|| self.compute_children())[id.index()]
    }

    /// Whether this oxc node has an ESTree counterpart.
    pub fn is_estree_node(&self, id: NodeId) -> bool {
        let kind = self.kind(id);
        matches!(kind, AstKind::Program(_)) || !is_transparent(kind)
    }

    pub fn type_name(&self, id: NodeId) -> Cow<'static, str> {
        estree_type(self.kind(id))
    }

    /// 1-based line of an offset.
    pub fn line(&self, offset: u32) -> usize {
        self.line_starts().partition_point(|start| *start <= offset)
    }

    pub fn line_start(&self, offset: u32) -> u32 {
        self.line_starts()[self.line(offset) - 1]
    }

    pub fn text(&self, span: Span) -> &'a str {
        span.source_text(self.source_text)
    }

    /// The previous element of the list (body, members, ...) that holds `id`.
    pub fn prev_sibling(&self, id: NodeId) -> Option<NodeId> {
        let siblings = self.list_siblings(id)?;
        let idx = self.index_in(siblings, id)?;
        idx.checked_sub(1).map(|i| siblings[i])
    }

    pub fn prev_siblings(&self, id: NodeId) -> &[NodeId] {
        let Some(siblings) = self.list_siblings(id) else { return &[] };
        let idx = self.index_in(siblings, id).unwrap_or(0);
        &siblings[..idx]
    }

    /// Position of `id` in a list of siblings sorted by start offset.
    fn index_in(&self, siblings: &[NodeId], id: NodeId) -> Option<usize> {
        let start = self.span(id).start;
        let first = siblings.partition_point(|s| self.span(*s).start < start);
        siblings[first..]
            .iter()
            .take_while(|s| self.span(**s).start == start)
            .position(|s| *s == id)
            .map(|i| first + i)
    }

    fn list_siblings(&self, id: NodeId) -> Option<&[NodeId]> {
        let parent = self.parent(id)?;
        let is_list = matches!(
            self.kind(parent),
            AstKind::Program(_)
                | AstKind::BlockStatement(_)
                | AstKind::FunctionBody(_)
                | AstKind::ClassBody(_)
                | AstKind::StaticBlock(_)
                | AstKind::TSModuleBlock(_)
                | AstKind::TSInterfaceBody(_)
                | AstKind::TSTypeLiteral(_)
                | AstKind::ObjectExpression(_)
                | AstKind::ArrayExpression(_)
                | AstKind::SwitchCase(_)
                | AstKind::TSEnumBody(_)
        );
        if !is_list {
            return None;
        }
        Some(self.children(parent))
    }

    /// The node behind a child field, e.g. `expr.node_id()`.
    fn node_of<T: GetNodeId>(&self, child: &T) -> Value<'a> {
        let mut id = child.node_id();
        // Skip oxc-only wrappers such as parentheses.
        while !self.is_estree_node(id) {
            let Some(first) = self.first_estree_descendant(id) else { return Value::Null };
            id = first;
        }
        Value::Node(id)
    }

    fn first_estree_descendant(&self, id: NodeId) -> Option<NodeId> {
        let span = self.span(id);
        self.nodes
            .iter()
            .skip(id.index() + 1)
            .take_while(|n| n.kind().span().start >= span.start && n.kind().span().end <= span.end)
            .find(|n| self.is_estree_node(n.id()) && self.parent(n.id()).is_some())
            .map(oxc_semantic::AstNode::id)
    }

    /// Read an ESTree field of a node, for selector attributes.
    #[expect(clippy::too_many_lines)]
    pub fn field(&self, id: NodeId, name: &str) -> Value<'a> {
        let kind = self.kind(id);
        if name == "type" {
            return Value::Str(estree_type(kind));
        }
        if name == "parent" {
            return self.parent(id).map_or(Value::Null, Value::Node);
        }
        match (kind, name) {
            (AstKind::IdentifierName(it), "name") => Value::Str(Cow::Borrowed(it.name.as_str())),
            (AstKind::IdentifierReference(it), "name") => {
                Value::Str(Cow::Borrowed(it.name.as_str()))
            }
            (AstKind::BindingIdentifier(it), "name") => Value::Str(Cow::Borrowed(it.name.as_str())),
            (AstKind::LabelIdentifier(it), "name") => Value::Str(Cow::Borrowed(it.name.as_str())),
            (AstKind::PrivateIdentifier(it), "name") => Value::Str(Cow::Borrowed(it.name.as_str())),
            (AstKind::JSXIdentifier(it), "name") => Value::Str(Cow::Borrowed(it.name.as_str())),
            (AstKind::StringLiteral(it), "value") => Value::Str(
                it.value
                    .as_str()
                    .map_or_else(|| Cow::Owned(it.value.display().to_string()), Cow::Borrowed),
            ),
            (AstKind::BooleanLiteral(it), "value") => Value::Bool(it.value),
            (AstKind::NumericLiteral(it), "value") => Value::Str(Cow::Owned(it.value.to_string())),

            (AstKind::MethodDefinition(it), _) => match name {
                "key" => self.node_of(&it.key),
                "value" => self.node_of(it.value.as_ref()),
                "kind" => Value::Str(Cow::Borrowed(match it.kind {
                    MethodDefinitionKind::Constructor => "constructor",
                    MethodDefinitionKind::Method => "method",
                    MethodDefinitionKind::Get => "get",
                    MethodDefinitionKind::Set => "set",
                })),
                "static" => Value::Bool(it.r#static),
                "computed" => Value::Bool(it.key.is_computed()),
                "override" => Value::Bool(it.r#override),
                "optional" => Value::Bool(it.optional),
                "accessibility" => accessibility(it.accessibility),
                _ => Value::Undefined,
            },
            (AstKind::PropertyDefinition(it), _) => match name {
                "key" => self.node_of(&it.key),
                "value" => it.value.as_ref().map_or(Value::Null, |v| self.node_of(v)),
                "static" => Value::Bool(it.r#static),
                "computed" => Value::Bool(it.key.is_computed()),
                "override" => Value::Bool(it.r#override),
                "optional" => Value::Bool(it.optional),
                "readonly" => Value::Bool(it.readonly),
                "declare" => Value::Bool(it.declare),
                "accessibility" => accessibility(it.accessibility),
                _ => Value::Undefined,
            },
            (AstKind::AccessorProperty(it), _) => match name {
                "key" => self.node_of(&it.key),
                "value" => it.value.as_ref().map_or(Value::Null, |v| self.node_of(v)),
                "static" => Value::Bool(it.r#static),
                "computed" => Value::Bool(it.key.is_computed()),
                "override" => Value::Bool(it.r#override),
                "accessibility" => accessibility(it.accessibility),
                _ => Value::Undefined,
            },
            (AstKind::ObjectProperty(it), _) => match name {
                "key" => self.node_of(&it.key),
                "value" => self.node_of(&it.value),
                "kind" => Value::Str(Cow::Borrowed("init")),
                "shorthand" => Value::Bool(it.shorthand),
                "method" => Value::Bool(false),
                "computed" => Value::Bool(it.key.is_computed()),
                _ => Value::Undefined,
            },
            (AstKind::ObjectMethodProperty(it), _) => match name {
                "key" => self.node_of(&it.key),
                "value" => self.node_of(it.value.as_ref()),
                "kind" => Value::Str(Cow::Borrowed(match it.kind {
                    ObjectMethodKind::Method => "init",
                    ObjectMethodKind::Get => "get",
                    ObjectMethodKind::Set => "set",
                })),
                "method" => Value::Bool(matches!(it.kind, ObjectMethodKind::Method)),
                "shorthand" => Value::Bool(false),
                "computed" => Value::Bool(it.key.is_computed()),
                _ => Value::Undefined,
            },
            (AstKind::TSPropertySignature(it), _) => match name {
                "key" => self.node_of(&it.key),
                "computed" => Value::Bool(it.key.is_computed()),
                "optional" => Value::Bool(it.optional),
                "readonly" => Value::Bool(it.readonly),
                _ => Value::Undefined,
            },
            (AstKind::TSMethodSignature(it), _) => match name {
                "key" => self.node_of(&it.key),
                "computed" => Value::Bool(it.key.is_computed()),
                "optional" => Value::Bool(it.optional),
                "kind" => Value::Str(Cow::Borrowed(match it.kind {
                    TSMethodSignatureKind::Method => "method",
                    TSMethodSignatureKind::Get => "get",
                    TSMethodSignatureKind::Set => "set",
                })),
                _ => Value::Undefined,
            },
            (AstKind::Function(it), _) => match name {
                "id" => it.id.as_ref().map_or(Value::Null, |v| self.node_of(v)),
                "async" => Value::Bool(it.r#async),
                "generator" => Value::Bool(it.generator),
                "declare" => Value::Bool(it.declare),
                "body" => it.body.as_ref().map_or(Value::Null, |v| self.node_of(v.as_ref())),
                _ => Value::Undefined,
            },
            (AstKind::ArrowFunctionExpression(it), _) => match name {
                "async" => Value::Bool(it.r#async),
                "expression" => Value::Bool(!matches!(it.body, ArrowFunctionBody::FunctionBody(_))),
                "body" => self.node_of(&it.body),
                _ => Value::Undefined,
            },
            (AstKind::Class(it), _) => match name {
                "id" => it.id.as_ref().map_or(Value::Null, |v| self.node_of(v)),
                "body" => self.node_of(it.body.as_ref()),
                "abstract" => Value::Bool(it.r#abstract),
                "declare" => Value::Bool(it.declare),
                _ => Value::Undefined,
            },
            (AstKind::VariableDeclaration(it), "kind") => {
                Value::Str(Cow::Borrowed(match it.kind {
                    VariableDeclarationKind::Var => "var",
                    VariableDeclarationKind::Let => "let",
                    VariableDeclarationKind::Const => "const",
                    VariableDeclarationKind::Using => "using",
                    VariableDeclarationKind::AwaitUsing => "await using",
                }))
            }
            (AstKind::VariableDeclaration(it), "declare") => Value::Bool(it.declare),
            (AstKind::VariableDeclarator(it), _) => match name {
                "id" => self.node_of(&it.id),
                "init" => it.init.as_ref().map_or(Value::Null, |v| self.node_of(v)),
                _ => Value::Undefined,
            },
            (AstKind::ExportDeclaration(it), "declaration") => self.node_of(&it.declaration),
            (AstKind::NullLiteral(_), "value")
            | (
                AstKind::ExportNamedDeclaration(_) | AstKind::ExportFromDeclaration(_),
                "declaration",
            ) => Value::Null,
            (AstKind::ExportDefaultDeclaration(it), "declaration") => self.node_of(&it.declaration),
            (AstKind::ExpressionStatement(it), "expression") => self.node_of(&it.expression),
            (AstKind::Decorator(it), "expression") => self.node_of(&it.expression),
            (AstKind::ChainExpression(it), "expression") => self.node_of(&it.expression),
            (AstKind::TSAsExpression(it), "expression") => self.node_of(&it.expression),
            (AstKind::TSSatisfiesExpression(it), "expression") => self.node_of(&it.expression),
            (AstKind::TSNonNullExpression(it), "expression") => self.node_of(&it.expression),
            (AstKind::CallExpression(it), "callee") => self.node_of(&it.callee),
            (AstKind::CallExpression(it), "optional") => Value::Bool(it.optional),
            (AstKind::NewExpression(it), "callee") => self.node_of(&it.callee),
            (AstKind::StaticMemberExpression(it), _) => match name {
                "object" => self.node_of(&it.object),
                "property" => self.node_of(&it.property),
                "computed" => Value::Bool(false),
                "optional" => Value::Bool(it.optional),
                _ => Value::Undefined,
            },
            (AstKind::ComputedMemberExpression(it), _) => match name {
                "object" => self.node_of(&it.object),
                "property" => self.node_of(&it.expression),
                "computed" => Value::Bool(true),
                "optional" => Value::Bool(it.optional),
                _ => Value::Undefined,
            },
            (AstKind::AssignmentExpression(it), _) => match name {
                "left" => self.node_of(&it.left),
                "right" => self.node_of(&it.right),
                "operator" => Value::Str(Cow::Borrowed(it.operator.as_str())),
                _ => Value::Undefined,
            },
            (AstKind::TSInterfaceDeclaration(it), _) => match name {
                "id" => self.node_of(&it.id),
                "body" => self.node_of(it.body.as_ref()),
                "declare" => Value::Bool(it.declare),
                _ => Value::Undefined,
            },
            (AstKind::TSTypeAliasDeclaration(it), _) => match name {
                "id" => self.node_of(&it.id),
                "typeAnnotation" => self.node_of(&it.type_annotation),
                "declare" => Value::Bool(it.declare),
                _ => Value::Undefined,
            },
            (AstKind::TSEnumDeclaration(it), _) => match name {
                "id" => self.node_of(&it.id),
                "const" => Value::Bool(it.r#const),
                "declare" => Value::Bool(it.declare),
                _ => Value::Undefined,
            },
            (AstKind::TSTypeAnnotation(it), "typeAnnotation") => self.node_of(&it.type_annotation),
            (AstKind::TSTypeReference(it), "typeName") => self.node_of(&it.type_name),
            _ => Value::Undefined,
        }
    }

    /// Read a dotted path such as `key.name`.
    pub fn path(&self, id: NodeId, path: &[String]) -> Value<'a> {
        let mut value = Value::Node(id);
        for key in path {
            value = match value {
                Value::Node(id) => self.field(id, key),
                Value::Str(s) if key == "length" => {
                    Value::Str(Cow::Owned(s.chars().count().to_string()))
                }
                _ => return Value::Undefined,
            };
        }
        value
    }

    // ---------------------------------------------------------------------
    // Tokens and comments
    // ---------------------------------------------------------------------

    fn comment_ending_at(&self, end: u32) -> Option<&'c Comment> {
        let idx = self.comments.partition_point(|c| c.span.end < end);
        self.comments.get(idx).filter(|c| c.span.end == end)
    }

    /// The token (including comments) that ends right before `pos`.
    pub fn token_before(&self, pos: u32) -> Option<TokenBefore<'c>> {
        let mut i = pos as usize;
        while i > 0 && is_js_whitespace_before(self.source_text, i) {
            i -= prev_char_len(self.source_text, i);
        }
        if i == 0 {
            return None;
        }
        let end = u32::try_from(i).unwrap_or(u32::MAX);
        if let Some(comment) = self.comment_ending_at(end) {
            return Some(TokenBefore::Comment(comment));
        }
        if self.source_text.as_bytes()[i - 1] == b'(' {
            return Some(TokenBefore::OpenParen(end - 1));
        }
        Some(TokenBefore::Other)
    }

    /// Whether any comment sits directly before `pos`.
    pub fn has_comments_before(&self, pos: u32) -> bool {
        matches!(self.token_before(pos), Some(TokenBefore::Comment(_)))
    }

    pub fn comment_value(&self, comment: &Comment) -> &'a str {
        let span = comment.span;
        let text = span.source_text(self.source_text);
        if comment.is_block() {
            text.get(2..text.len().saturating_sub(2)).unwrap_or_default()
        } else {
            text.get(2..).unwrap_or_default()
        }
    }
}

fn accessibility<'s>(value: Option<TSAccessibility>) -> Value<'s> {
    match value {
        Some(TSAccessibility::Private) => Value::Str(Cow::Borrowed("private")),
        Some(TSAccessibility::Protected) => Value::Str(Cow::Borrowed("protected")),
        Some(TSAccessibility::Public) => Value::Str(Cow::Borrowed("public")),
        None => Value::Undefined,
    }
}

fn prev_char_len(text: &str, i: usize) -> usize {
    text[..i].chars().next_back().map_or(1, char::len_utf8)
}

fn is_js_whitespace_before(text: &str, i: usize) -> bool {
    text[..i].chars().next_back().is_some_and(|c| {
        matches!(
            c,
            ' ' | '\t'
                | '\n'
                | '\r'
                | '\u{b}'
                | '\u{c}'
                | '\u{a0}'
                | '\u{feff}'
                | '\u{2028}'
                | '\u{2029}'
        ) || (c.is_whitespace())
    })
}

/// oxc nodes that have no ESTree counterpart. Their children are attached to the nearest
/// ESTree ancestor.
fn is_transparent(kind: AstKind) -> bool {
    match kind {
        AstKind::FormalParameters(_)
        | AstKind::FormalParameterRest(_)
        | AstKind::CatchParameter(_)
        | AstKind::ParenthesizedExpression(_)
        | AstKind::TSParenthesizedType(_)
        | AstKind::Hashbang(_)
        | AstKind::Elision(_)
        | AstKind::JSDocNullableType(_)
        | AstKind::JSDocNonNullableType(_)
        | AstKind::JSDocUnknownType(_) => true,
        AstKind::FormalParameter(param) => {
            param.accessibility.is_none() && !param.readonly && !param.r#override
        }
        _ => false,
    }
}

/// The ESTree / typescript-eslint `type` of a node.
pub fn estree_type(kind: AstKind) -> Cow<'static, str> {
    let name = match kind {
        AstKind::IdentifierName(_)
        | AstKind::IdentifierReference(_)
        | AstKind::BindingIdentifier(_)
        | AstKind::LabelIdentifier(_)
        | AstKind::TSIndexSignatureName(_) => "Identifier",
        AstKind::BooleanLiteral(_)
        | AstKind::NullLiteral(_)
        | AstKind::NumericLiteral(_)
        | AstKind::StringLiteral(_)
        | AstKind::BigIntLiteral(_)
        | AstKind::RegExpLiteral(_) => "Literal",
        AstKind::ObjectProperty(_)
        | AstKind::ObjectMethodProperty(_)
        | AstKind::BindingProperty(_)
        | AstKind::AssignmentTargetPropertyIdentifier(_)
        | AstKind::AssignmentTargetPropertyProperty(_) => "Property",
        AstKind::StaticMemberExpression(_)
        | AstKind::ComputedMemberExpression(_)
        | AstKind::PrivateFieldExpression(_) => "MemberExpression",
        AstKind::Function(func) => match func.r#type {
            FunctionType::FunctionDeclaration => "FunctionDeclaration",
            FunctionType::FunctionExpression => "FunctionExpression",
            FunctionType::TSDeclareFunction => "TSDeclareFunction",
            FunctionType::TSEmptyBodyFunctionExpression => "TSEmptyBodyFunctionExpression",
        },
        AstKind::Class(class) => match class.r#type {
            ClassType::ClassDeclaration => "ClassDeclaration",
            ClassType::ClassExpression => "ClassExpression",
        },
        AstKind::MethodDefinition(method) => match method.r#type {
            MethodDefinitionType::MethodDefinition => "MethodDefinition",
            MethodDefinitionType::TSAbstractMethodDefinition => "TSAbstractMethodDefinition",
        },
        AstKind::PropertyDefinition(prop) => match prop.r#type {
            PropertyDefinitionType::PropertyDefinition => "PropertyDefinition",
            PropertyDefinitionType::TSAbstractPropertyDefinition => "TSAbstractPropertyDefinition",
        },
        AstKind::AccessorProperty(prop) => match prop.r#type {
            AccessorPropertyType::AccessorProperty => "AccessorProperty",
            AccessorPropertyType::TSAbstractAccessorProperty => "TSAbstractAccessorProperty",
        },
        AstKind::FunctionBody(_) => "BlockStatement",
        AstKind::Directive(_) => "ExpressionStatement",
        AstKind::ExportDeclaration(_) | AstKind::ExportFromDeclaration(_) => {
            "ExportNamedDeclaration"
        }
        AstKind::TSExternalModuleDeclaration(_)
        | AstKind::TSNamespaceDeclaration(_)
        | AstKind::TSGlobalDeclaration(_) => "TSModuleDeclaration",
        AstKind::FormalParameter(_) => "TSParameterProperty",
        AstKind::BindingRestElement(_) | AstKind::AssignmentTargetRest(_) => "RestElement",
        AstKind::AssignmentTargetWithDefault(_) => "AssignmentPattern",
        AstKind::ArrayAssignmentTarget(_) => "ArrayPattern",
        AstKind::ObjectAssignmentTarget(_) => "ObjectPattern",
        AstKind::TSClassImplements(_) => "TSClassImplements",
        _ => return Cow::Owned(format!("{:?}", kind.ty())),
    };
    Cow::Borrowed(name)
}

/// Whether the ESTree node type is a function (`/Function/` in eslint-plugin-jsdoc).
pub fn is_function_type(name: &str) -> bool {
    name.contains("Function")
}
