//! Port of the comment lookup in `@es-joy/jsdoccomment` (`getReducedASTNode`,
//! `findJSDocComment` and `getJSDocComment`).

use oxc_ast::{AstKind, Comment, ast::*};
use oxc_semantic::NodeId;
use oxc_syntax::node::GetNodeId;

use super::estree::{TokenBefore, Tree, is_function_type};

/// The jsdoc settings the lookup depends on.
#[derive(Debug, Clone, Copy)]
pub struct CommentSettings {
    pub min_lines: u32,
    pub max_lines: u32,
    pub skip_invoked_expressions: bool,
}

/// Where a lookup starts: a node, or a line comment found above one.
#[derive(Debug, Clone, Copy)]
enum Cursor<'c> {
    Node(NodeId),
    Comment(&'c Comment),
}

impl<'a, 'c> Tree<'a, 'c> {
    /// `getDecorator`: the first decorator of the node, of its declaration, or of its parent.
    pub fn decorator(&self, id: NodeId) -> Option<NodeId> {
        let first = |decorators: &oxc_allocator::Vec<'a, Decorator<'a>>| {
            decorators.first().map(GetNodeId::node_id)
        };
        let of_declaration = match self.kind(id) {
            AstKind::ExportDeclaration(export) => match &export.declaration {
                Declaration::ClassDeclaration(class) => first(&class.decorators),
                _ => None,
            },
            AstKind::ExportDefaultDeclaration(export) => match &export.declaration {
                ExportDefaultDeclarationKind::ClassDeclaration(class)
                | ExportDefaultDeclarationKind::ClassExpression(class) => first(&class.decorators),
                _ => None,
            },
            _ => None,
        };
        of_declaration
            .or_else(|| self.own_decorator(id))
            .or_else(|| self.parent(id).and_then(|parent| self.own_decorator(parent)))
    }

    fn own_decorator(&self, id: NodeId) -> Option<NodeId> {
        let decorators = match self.kind(id) {
            AstKind::Class(class) => &class.decorators,
            AstKind::MethodDefinition(method) => &method.decorators,
            AstKind::PropertyDefinition(prop) => &prop.decorators,
            AstKind::AccessorProperty(prop) => &prop.decorators,
            AstKind::FormalParameter(param) => &param.decorators,
            _ => return None,
        };
        decorators.first().map(GetNodeId::node_id)
    }

    fn looks_like_export(&self, id: NodeId) -> bool {
        matches!(
            self.type_name(id).as_ref(),
            "ExportDefaultDeclaration"
                | "ExportNamedDeclaration"
                | "ExportAllDeclaration"
                | "ExportSpecifier"
        )
    }

    /// `getTSFunctionComment`
    fn ts_function_comment(&self, id: NodeId) -> NodeId {
        let Some(parent) = self.parent(id) else { return id };
        let Some(grandparent) = self.parent(parent) else { return id };
        let parent_type = self.type_name(parent);
        let grandparent_type = self.type_name(grandparent);
        if parent_type != "TSTypeAnnotation" {
            if parent_type == "TSTypeAliasDeclaration"
                && grandparent_type == "ExportNamedDeclaration"
            {
                return grandparent;
            }
            return id;
        }
        let great_grandparent = self.parent(grandparent);
        let great_great_grandparent = great_grandparent.and_then(|n| self.parent(n));
        match grandparent_type.as_ref() {
            "PropertyDefinition"
            | "ClassProperty"
            | "TSDeclareFunction"
            | "TSMethodSignature"
            | "TSPropertySignature" => return grandparent,
            "ArrowFunctionExpression" => {
                let Some(ggp) = great_grandparent else { return id };
                if self.type_name(ggp) == "VariableDeclarator" {
                    return great_great_grandparent.and_then(|n| self.parent(n)).unwrap_or(id);
                }
                return id;
            }
            "FunctionExpression" => {
                if great_great_grandparent.is_none() {
                    return id;
                }
                if let Some(ggp) = great_grandparent
                    && self.type_name(ggp) == "MethodDefinition"
                {
                    return ggp;
                }
                if grandparent_type != "Identifier" {
                    return id;
                }
            }
            _ => {
                if grandparent_type != "Identifier" {
                    return id;
                }
            }
        }
        let (Some(ggp), Some(gggp)) = (great_grandparent, great_great_grandparent) else {
            return id;
        };
        match self.type_name(ggp).as_ref() {
            "ArrowFunctionExpression" => {
                if self.type_name(gggp) == "VariableDeclarator"
                    && self.parent(gggp).is_some_and(|n| self.type_name(n) == "VariableDeclaration")
                {
                    return self.parent(gggp).unwrap_or(id);
                }
                id
            }
            "FunctionDeclaration" => ggp,
            "VariableDeclarator" if self.type_name(gggp) == "VariableDeclaration" => gggp,
            _ => id,
        }
    }

    /// `getReducedASTNode`: the node whose leading comment documents `id`.
    pub fn reduced_node(&self, id: NodeId, skip_invoked_expressions: bool) -> NodeId {
        let node_type = self.type_name(id);
        let Some(mut parent) = self.parent(id) else { return id };
        match node_type.as_ref() {
            "TSFunctionType" => self.ts_function_comment(id),
            "TSInterfaceDeclaration"
            | "TSTypeAliasDeclaration"
            | "TSEnumDeclaration"
            | "ClassDeclaration"
            | "FunctionDeclaration" => {
                if self.looks_like_export(parent) {
                    parent
                } else {
                    id
                }
            }
            "TSDeclareFunction"
            | "ClassExpression"
            | "ObjectExpression"
            | "ArrowFunctionExpression"
            | "TSEmptyBodyFunctionExpression"
            | "FunctionExpression" => {
                let parent_type = self.type_name(parent);
                let invoked = matches!(
                    parent_type.as_ref(),
                    "CallExpression" | "OptionalCallExpression" | "NewExpression"
                );
                if invoked && !skip_invoked_expressions {
                    return id;
                }
                let mut pos = self.span(id).start;
                loop {
                    match self.token_before(pos) {
                        Some(TokenBefore::OpenParen(paren)) => pos = paren,
                        Some(TokenBefore::Comment(comment)) if comment.is_block() => return id,
                        _ => break,
                    }
                }
                if self.has_comments_before(self.span(id).start) {
                    return id;
                }
                let mut current = Some(parent);
                while let Some(p) = current {
                    let p_type = self.type_name(p);
                    if self.has_comments_before(self.span(p).start)
                        || is_function_type(&p_type)
                        || is_allowable_comment_node(&p_type)
                    {
                        break;
                    }
                    current = self.parent(p);
                }
                if let Some(p) = current {
                    parent = p;
                    let p_type = self.type_name(p);
                    if p_type != "FunctionDeclaration" && p_type != "Program" {
                        if let Some(pp) = self.parent(p)
                            && self.type_name(pp) == "ExportNamedDeclaration"
                        {
                            return pp;
                        }
                        return parent;
                    }
                }
                id
            }
            _ => id,
        }
    }

    /// `findJSDocComment`: the JSDoc block right above the node, within the line limits.
    pub fn find_jsdoc_comment(&self, id: NodeId, settings: CommentSettings) -> Option<&'c Comment> {
        let mut cursor = Cursor::Node(id);
        let mut paren: Option<u32> = None;
        let token = loop {
            if let Cursor::Node(node) = cursor
                && let Some(decorator) = self.decorator(node)
            {
                cursor = Cursor::Node(decorator);
            }
            let start = match cursor {
                Cursor::Node(node) => self.span(node).start,
                Cursor::Comment(comment) => comment.span.start,
            };
            let mut token = self.token_before(start);
            if let Some(TokenBefore::OpenParen(paren_pos)) = token {
                paren = Some(paren_pos);
                token = self.token_before(paren_pos);
            }
            let Some(TokenBefore::Comment(comment)) = token else { return None };
            if comment.is_line() {
                cursor = Cursor::Comment(comment);
                continue;
            }
            break comment;
        };
        let value = self.comment_value(token);
        let is_jsdoc =
            value.starts_with('*') && value[1..].chars().next().is_some_and(char::is_whitespace);
        if !is_jsdoc {
            return None;
        }
        let current_start = match cursor {
            Cursor::Node(node) => self.span(node).start,
            Cursor::Comment(comment) => comment.span.start,
        };
        let end = paren.map_or(token.span.end, |p| p + 1);
        let current_line = self.line(current_start);
        let end_line = self.line(end.saturating_sub(1).max(token.span.start));
        let distance = current_line.saturating_sub(end_line);
        let distance = u32::try_from(distance).unwrap_or(u32::MAX);
        // `currentNode.loc.start.line - tokenBefore.loc.end.line` may be negative only when
        // both are on the same line, which is `0`.
        (distance >= settings.min_lines && distance <= settings.max_lines).then_some(token)
    }

    /// `getJSDocComment`
    pub fn get_jsdoc_comment(
        &self,
        id: NodeId,
        settings: CommentSettings,
        check_overloads: bool,
    ) -> Option<&'c Comment> {
        let reduced = self.reduced_node(id, settings.skip_invoked_expressions);
        let comment = self.find_jsdoc_comment(reduced, settings);
        if comment.is_none() && check_overloads {
            let name = self.current_overload_name(reduced);
            let prev = self.previous_overload_sibling(reduced);
            if let (Some(prev), Some(name)) = (prev, name)
                && self.previous_overload_name(prev).as_deref() == Some(name.as_str())
                && (!self.is_overload_method_node(reduced)
                    || self.is_matching_method_overload_sibling(reduced, prev))
            {
                return self.get_jsdoc_comment(prev, settings, check_overloads);
            }
        }
        comment
    }

    fn is_overload_method_node(&self, id: NodeId) -> bool {
        matches!(self.type_name(id).as_ref(), "MethodDefinition" | "TSAbstractMethodDefinition")
    }

    fn method_key_name(&self, id: NodeId) -> Option<String> {
        let AstKind::MethodDefinition(method) = self.kind(id) else { return None };
        match &method.key {
            PropertyKey::StaticIdentifier(ident) => Some(ident.name.to_string()),
            PropertyKey::PrivateIdentifier(ident) => Some(ident.name.to_string()),
            _ => None,
        }
    }

    fn function_name(func: &Function) -> Option<String> {
        func.id.as_ref().map(|id| id.name.to_string())
    }

    fn current_overload_name(&self, id: NodeId) -> Option<String> {
        match self.kind(id) {
            AstKind::Function(func)
                if matches!(
                    func.r#type,
                    FunctionType::TSDeclareFunction | FunctionType::FunctionDeclaration
                ) =>
            {
                Self::function_name(func)
            }
            AstKind::ExportDeclaration(export) => match &export.declaration {
                Declaration::FunctionDeclaration(func) => Self::function_name(func),
                _ => None,
            },
            AstKind::MethodDefinition(method) if !method.key.is_computed() => {
                self.method_key_name(id)
            }
            _ => None,
        }
    }

    fn previous_overload_name(&self, id: NodeId) -> Option<String> {
        match self.kind(id) {
            AstKind::Function(func) if func.r#type == FunctionType::TSDeclareFunction => {
                Self::function_name(func)
            }
            AstKind::ExportDeclaration(export) => match &export.declaration {
                Declaration::FunctionDeclaration(func)
                    if func.r#type == FunctionType::TSDeclareFunction =>
                {
                    Self::function_name(func)
                }
                _ => None,
            },
            AstKind::MethodDefinition(method) if !method.key.is_computed() => {
                self.method_key_name(id)
            }
            _ => None,
        }
    }

    fn previous_overload_sibling(&self, id: NodeId) -> Option<NodeId> {
        let parent = self.parent(id)?;
        let is_statement_list = |n: NodeId| {
            matches!(
                self.kind(n),
                AstKind::BlockStatement(_)
                    | AstKind::FunctionBody(_)
                    | AstKind::Program(_)
                    | AstKind::StaticBlock(_)
                    | AstKind::TSModuleBlock(_)
            )
        };
        if self.is_overload_method_node(id) && matches!(self.kind(parent), AstKind::ClassBody(_)) {
            return self.prev_sibling(id);
        }
        if self.type_name(parent) == "ExportNamedDeclaration" {
            let grandparent = self.parent(parent)?;
            if !is_statement_list(grandparent) {
                return None;
            }
            return self.prev_sibling(parent);
        }
        if !is_statement_list(parent) {
            return None;
        }
        self.prev_sibling(id)
    }

    fn method_overload_info(&self, id: NodeId) -> Option<(bool, &'static str, String, bool)> {
        let AstKind::MethodDefinition(method) = self.kind(id) else { return None };
        if method.key.is_computed() {
            return None;
        }
        let kind = match method.kind {
            MethodDefinitionKind::Method => "method",
            MethodDefinitionKind::Constructor => "constructor",
            _ => return None,
        };
        let PropertyKey::StaticIdentifier(ident) = &method.key else { return None };
        let bodyless = method.r#type == MethodDefinitionType::TSAbstractMethodDefinition
            || method.value.r#type == FunctionType::TSEmptyBodyFunctionExpression;
        Some((bodyless, kind, ident.name.to_string(), method.r#static))
    }

    fn is_matching_method_overload_sibling(&self, id: NodeId, prev: NodeId) -> bool {
        let (Some(current), Some(previous)) =
            (self.method_overload_info(id), self.method_overload_info(prev))
        else {
            return false;
        };
        previous.0 && previous.2 == current.2 && previous.1 == current.1 && previous.3 == current.3
    }
}

fn is_allowable_comment_node(name: &str) -> bool {
    matches!(
        name,
        "AssignmentPattern"
            | "VariableDeclaration"
            | "ExpressionStatement"
            | "MethodDefinition"
            | "Property"
            | "ObjectProperty"
            | "ClassProperty"
            | "PropertyDefinition"
            | "ExportDefaultDeclaration"
            | "ReturnStatement"
    )
}
