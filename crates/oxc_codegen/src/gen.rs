use std::ops::Not;

use cow_utils::CowUtils;

use oxc_ast::{Comment, ast::*, match_member_expression};
use oxc_span::{GetSpan, Span};
use oxc_str::JSStr;
use oxc_syntax::{
    node::{GetNodeId, NodeId},
    operator::UnaryOperator,
    precedence::{GetPrecedence, Precedence},
};

use crate::{
    Codegen, Context, Operator, Quote,
    binary_expr_visitor::{BinaryExpressionVisitor, Binaryish},
    cjs_module_lexer,
    comment::{AnnotationKind, CommentList, Slot},
};

/// Generate source code for an AST node.
pub trait Gen: GetSpan {
    /// Generate code for an AST node.
    fn r#gen(&self, p: &mut Codegen, ctx: Context);

    /// Generate code for an AST node. Alias for `gen`.
    #[inline]
    fn print(&self, p: &mut Codegen, ctx: Context) {
        self.r#gen(p, ctx);
    }
}

/// A statement and its unbraced body share one line ending. Leave it to the
/// outermost printer so it can emit trailing comments first.
pub trait GenStatement: GetSpan {
    fn gen_statement(&self, p: &mut Codegen, ctx: Context);
}

impl<T: GenStatement> Gen for T {
    #[inline]
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        self.gen_statement(p, ctx);
        p.print_statement_newline();
    }
}

/// Generate source code for an expression.
pub trait GenExpr: GetSpan {
    /// Generate code for an expression, respecting operator precedence.
    fn gen_expr(&self, p: &mut Codegen, precedence: Precedence, ctx: Context);

    /// Print an expression and map chain punctuation after a postfix operand ending in `)` or `]`.
    /// When dispatching to the same expression's concrete node, use [`Self::gen_expr`] to avoid
    /// mapping the punctuation twice.
    #[inline]
    fn print_expr(&self, p: &mut Codegen, precedence: Precedence, ctx: Context) {
        self.gen_expr(p, precedence, ctx);
        p.add_source_mapping_after_postfix(self.span(), precedence);
    }
}

impl Codegen<'_> {
    fn print_with_inline_comments(&mut self, node: &(impl Gen + GetNodeId), ctx: Context) {
        let id = node.node_id();
        self.print_inline_leading_comments(id);
        node.print(self, ctx);
        self.print_inline_trailing_comments(id);
    }
}

impl Gen for Program<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.source_type = self.source_type;

        if let Some(hashbang) = &self.hashbang {
            hashbang.print(p, ctx);
        }
        p.print_leading_comments(NodeId::ROOT);
        p.print_dangling_comments(NodeId::ROOT);
        p.print_directives_and_statements(&self.directives, &self.body, ctx);
        p.print_semicolon_if_needed();
        p.print_program_trailing_comments();
    }
}

impl Gen for Hashbang<'_> {
    fn r#gen(&self, p: &mut Codegen, _ctx: Context) {
        p.print_str("#!");
        p.print_str(self.value.as_str());
        p.print_hard_newline();
        p.print_trailing_comments(self.node_id());
    }
}

impl GenStatement for Directive<'_> {
    fn gen_statement(&self, p: &mut Codegen, _ctx: Context) {
        p.print_leading_comments(self.node_id());
        p.print_indent();
        p.add_source_mapping(self.span);
        // A Use Strict Directive may not contain an EscapeSequence or LineContinuation.
        // So here should print original `directive` value, the `expression` value is escaped str.
        // See https://github.com/babel/babel/blob/v7.26.2/packages/babel-generator/src/generators/base.ts#L64
        let directive = self.directive.as_str();

        let mut bytes = directive.as_bytes().iter();
        let mut quote = p.quote;
        while let Some(&b) = bytes.next() {
            match b {
                b'"' => {
                    quote = Quote::Single;
                    break;
                }
                b'\'' => {
                    quote = Quote::Double;
                    break;
                }
                b'\\' => {
                    bytes.next();
                }
                _ => {}
            }
        }
        quote.print(p);
        p.print_directive_raw(directive);
        quote.print(p);
        p.print_inline_trailing_comments(self.expression.node_id());
        p.print_ascii_byte(b';');
        p.print_statement_trailing_comments(self.node_id());
    }
}

impl GenStatement for Statement<'_> {
    fn gen_statement(&self, p: &mut Codegen, ctx: Context) {
        p.print_statement(self, ctx, false);
    }
}

impl Codegen<'_> {
    pub(crate) fn print_statement(&mut self, stmt: &Statement<'_>, ctx: Context, newline: bool) {
        if !self.comments.is_empty() {
            self.print_statement_comments(stmt, newline);
        } else if newline {
            self.print_statement_newline();
        }
        match stmt {
            // Most common statements first (based on parser order and frequency)
            Statement::BlockStatement(stmt) => stmt.gen_statement(self, ctx),
            Statement::ExpressionStatement(stmt) => stmt.gen_statement(self, ctx),
            Statement::VariableDeclaration(decl) => {
                self.print_indent();
                decl.print(self, ctx);
                self.print_semicolon_after_statement();
            }
            Statement::IfStatement(stmt) => stmt.gen_statement(self, ctx),
            Statement::ReturnStatement(stmt) => stmt.gen_statement(self, ctx),
            Statement::FunctionDeclaration(decl) => {
                if decl.pure && self.options.print_annotation_comment() {
                    self.print_indent();
                    self.print_annotation_comment(
                        decl.node_id(),
                        AnnotationKind::NoSideEffects,
                        true,
                    );
                }
                self.print_indent();
                decl.print(self, ctx);
            }
            Statement::ForStatement(stmt) => stmt.gen_statement(self, ctx),
            Statement::WhileStatement(stmt) => stmt.gen_statement(self, ctx),
            Statement::DoWhileStatement(stmt) => stmt.gen_statement(self, ctx),
            Statement::SwitchStatement(stmt) => stmt.gen_statement(self, ctx),
            Statement::BreakStatement(stmt) => stmt.gen_statement(self, ctx),
            Statement::ContinueStatement(stmt) => stmt.gen_statement(self, ctx),
            Statement::TryStatement(stmt) => stmt.gen_statement(self, ctx),
            Statement::ThrowStatement(stmt) => stmt.gen_statement(self, ctx),
            Statement::ForInStatement(stmt) => stmt.gen_statement(self, ctx),
            Statement::ForOfStatement(stmt) => stmt.gen_statement(self, ctx),
            Statement::ClassDeclaration(decl) => {
                self.print_indent();
                decl.print(self, ctx);
            }
            Statement::LabeledStatement(stmt) => stmt.gen_statement(self, ctx),
            Statement::EmptyStatement(stmt) => stmt.gen_statement(self, ctx),
            Statement::ImportDeclaration(decl) => decl.gen_statement(self, ctx),
            Statement::ExportDeclaration(decl) => decl.gen_statement(self, ctx),
            Statement::ExportNamedDeclaration(decl) => decl.gen_statement(self, ctx),
            Statement::ExportFromDeclaration(decl) => decl.gen_statement(self, ctx),
            Statement::ExportDefaultDeclaration(decl) => decl.gen_statement(self, ctx),
            Statement::ExportAllDeclaration(decl) => decl.gen_statement(self, ctx),
            Statement::WithStatement(stmt) => stmt.gen_statement(self, ctx),
            Statement::DebuggerStatement(stmt) => stmt.gen_statement(self, ctx),
            // TypeScript-specific (less common)
            Statement::TSExternalModuleDeclaration(decl) => {
                self.print_indent();
                decl.print(self, ctx);
            }
            Statement::TSNamespaceDeclaration(decl) => {
                self.print_indent();
                decl.print(self, ctx);
            }
            Statement::TSGlobalDeclaration(decl) => {
                self.print_indent();
                decl.print(self, ctx);
            }
            Statement::TSTypeAliasDeclaration(decl) => {
                self.print_indent();
                decl.print(self, ctx);
                self.print_semicolon_after_statement();
            }
            Statement::TSInterfaceDeclaration(decl) => {
                self.print_indent();
                decl.print(self, ctx);
            }
            Statement::TSEnumDeclaration(decl) => {
                self.print_indent();
                decl.print(self, ctx);
            }
            Statement::TSExportAssignment(decl) => decl.gen_statement(self, ctx),
            Statement::TSNamespaceExportDeclaration(decl) => decl.gen_statement(self, ctx),
            Statement::TSImportEqualsDeclaration(decl) => {
                self.print_indent();
                decl.print(self, ctx);
                self.print_semicolon_after_statement();
            }
        }
        if self.has_any_comments_in_slot(Slot::Trailing) {
            self.print_statement_trailing_comments(stmt.node_id());
        }
    }
}

impl GenStatement for ExpressionStatement<'_> {
    fn gen_statement(&self, p: &mut Codegen, _ctx: Context) {
        if !p.options.minify && (p.indent > 0 || p.print_next_indent_as_space) {
            p.print_indent();
            p.add_source_mapping(self.span);
        }
        p.start_of_stmt = p.code_len();
        if p.has_leading_comments(self.expression.node_id()) {
            p.print_parenthesized_expression(&self.expression, Context::empty());
        } else {
            p.print_expression(&self.expression);
        }
        if !p.comments.is_empty() {
            p.print_inline_trailing_comments(self.expression.node_id());
            p.print_inline_dangling_comments(self.node_id());
        }
        p.print_semicolon_after_statement();
    }
}

impl GenStatement for IfStatement<'_> {
    fn gen_statement(&self, p: &mut Codegen, ctx: Context) {
        p.print_indent();
        print_if(self, p, ctx);
    }
}

impl Codegen<'_> {
    fn print_control_flow_expression(&mut self, expr: &Expression<'_>, precedence: Precedence) {
        self.print_leading_comments_before_expression(expr);
        expr.print_expr(self, precedence, Context::empty());
        self.print_inline_trailing_comments(expr.node_id());
    }
}

fn print_if(if_stmt: &IfStatement<'_>, p: &mut Codegen, ctx: Context) {
    p.print_space_before_identifier();
    // A synthetic condition can contain source expressions, such as the props
    // compared by React Compiler cache checks. Mapping those expressions makes
    // coverage tools attribute the generated branches to the original source.
    #[cfg(feature = "sourcemap")]
    let synthetic_sourcemap = if if_stmt.span.is_empty() {
        p.add_unmapped_source_mapping();
        p.sourcemap_builder.take()
    } else {
        None
    };
    p.add_source_mapping(if_stmt.span);
    p.print_str("if");
    p.print_soft_space();
    p.print_ascii_byte(b'(');
    p.print_control_flow_expression(&if_stmt.test, Precedence::Lowest);
    p.print_ascii_byte(b')');
    #[cfg(feature = "sourcemap")]
    if let Some(builder) = synthetic_sourcemap {
        p.sourcemap_builder = Some(builder);
    }

    match &if_stmt.consequent {
        Statement::BlockStatement(block) => {
            p.print_soft_space();
            p.print_block_statement(block, ctx);
            if if_stmt.alternate.is_some() {
                p.print_inline_trailing_comments(block.node_id());
                p.print_soft_space_after_comments();
            } else {
                p.print_statement_trailing_comments(block.node_id());
            }
        }
        stmt if wrap_to_avoid_ambiguous_else(stmt) => {
            p.print_soft_space();
            p.print_curly_braces(stmt.span(), false, Some(stmt.node_id()), |p| {
                stmt.print(p, ctx);
                p.needs_semicolon = false;
            });
            if if_stmt.alternate.is_some() {
                p.print_soft_space();
            }
        }
        stmt => {
            p.print_body(stmt, ctx);
            if if_stmt.alternate.is_some() {
                p.print_statement_newline();
                p.print_indent();
            }
        }
    }
    if let Some(alternate) = if_stmt.alternate.as_ref() {
        p.print_semicolon_if_needed();
        p.print_space_before_identifier();
        if if_stmt.span.is_empty() {
            p.add_unmapped_source_mapping();
        }
        p.print_str("else");
        p.print_body(alternate, ctx);
    }
}

// <https://github.com/evanw/esbuild/blob/e6a8169c3a574f4c67d4cdd5f31a938b53eb7421/internal/js_printer/js_printer.go#L3444>
fn wrap_to_avoid_ambiguous_else(stmt: &Statement) -> bool {
    let mut current = stmt;
    loop {
        current = match current {
            Statement::IfStatement(if_stmt) => {
                if let Some(stmt) = &if_stmt.alternate {
                    stmt
                } else {
                    return true;
                }
            }
            Statement::ForStatement(for_stmt) => &for_stmt.body,
            Statement::ForOfStatement(for_of_stmt) => &for_of_stmt.body,
            Statement::ForInStatement(for_in_stmt) => &for_in_stmt.body,
            Statement::WhileStatement(while_stmt) => &while_stmt.body,
            Statement::WithStatement(with_stmt) => &with_stmt.body,
            Statement::LabeledStatement(labeled_stmt) => &labeled_stmt.body,
            _ => return false,
        }
    }
}

impl GenStatement for BlockStatement<'_> {
    fn gen_statement(&self, p: &mut Codegen, ctx: Context) {
        p.print_indent();
        p.print_block_statement(self, ctx);
    }
}

impl GenStatement for ForStatement<'_> {
    fn gen_statement(&self, p: &mut Codegen, ctx: Context) {
        p.print_indent();
        p.print_space_before_identifier();
        p.add_source_mapping(self.span);
        p.print_str("for");
        p.print_soft_space();
        p.print_ascii_byte(b'(');

        if let Some(init) = &self.init {
            init.print(p, Context::FORBID_IN);
        }

        p.print_semicolon();

        if let Some(test) = self.test.as_ref() {
            p.print_soft_space();
            p.print_control_flow_expression(test, Precedence::Lowest);
        }

        p.print_semicolon();

        if let Some(update) = self.update.as_ref() {
            p.print_soft_space();
            p.print_control_flow_expression(update, Precedence::Lowest);
        }

        p.print_ascii_byte(b')');
        p.print_body(&self.body, ctx);
    }
}

impl GenStatement for ForInStatement<'_> {
    fn gen_statement(&self, p: &mut Codegen, ctx: Context) {
        p.print_indent();
        p.print_space_before_identifier();
        p.add_source_mapping(self.span);
        p.print_str("for");
        p.print_soft_space();
        p.print_ascii_byte(b'(');
        self.left.print(p, Context::FORBID_IN);
        p.print_soft_space_after_comments();
        p.print_space_before_identifier();
        p.print_str("in");
        p.print_soft_space();
        p.print_control_flow_expression(&self.right, Precedence::Lowest);
        p.print_ascii_byte(b')');
        p.print_body(&self.body, ctx);
    }
}

/// Whether the leading token a `for...of` head would emit is `let`, which is
/// forbidden unparenthesized (`for ((let.x) of y)`).
fn for_of_head_starts_with_let(left: &ForStatementLeft, p: &Codegen) -> bool {
    match left {
        ForStatementLeft::AssignmentTargetIdentifier(id) => {
            p.get_identifier_reference_name(id) == "let"
        }
        ForStatementLeft::ComputedMemberExpression(m) => computed_object_starts_with_let(m, p),
        ForStatementLeft::StaticMemberExpression(m) => expr_starts_with_let(&m.object, p),
        ForStatementLeft::PrivateFieldExpression(m) => expr_starts_with_let(&m.object, p),
        ForStatementLeft::TSNonNullExpression(e) => expr_starts_with_let(&e.expression, p),
        _ => false,
    }
}

fn expr_starts_with_let(expr: &Expression, p: &Codegen) -> bool {
    match expr {
        Expression::Identifier(id) => p.get_identifier_reference_name(id) == "let",
        Expression::ComputedMemberExpression(m) => computed_object_starts_with_let(m, p),
        Expression::StaticMemberExpression(m) => expr_starts_with_let(&m.object, p),
        Expression::PrivateFieldExpression(m) => expr_starts_with_let(&m.object, p),
        Expression::CallExpression(e) => expr_starts_with_let(&e.callee, p),
        Expression::TaggedTemplateExpression(e) => expr_starts_with_let(&e.tag, p),
        Expression::TSNonNullExpression(e) => expr_starts_with_let(&e.expression, p),
        // Codegen drops redundant parens (`(let).x` -> `let.x`).
        Expression::ParenthesizedExpression(e) => expr_starts_with_let(&e.expression, p),
        _ => false,
    }
}

/// A computed member whose object is a `let` identifier (ignoring parentheses and
/// TS wrappers) prints as `(let)[...]`, so it doesn't start with `let`.
fn computed_object_starts_with_let(m: &ComputedMemberExpression, p: &Codegen) -> bool {
    m.object.get_identifier_reference().is_none_or(|r| p.get_identifier_reference_name(r) != "let")
        && expr_starts_with_let(&m.object, p)
}

impl GenStatement for ForOfStatement<'_> {
    fn gen_statement(&self, p: &mut Codegen, ctx: Context) {
        p.print_indent();
        p.print_space_before_identifier();
        p.add_source_mapping(self.span);
        p.print_str("for");
        if self.r#await {
            p.print_str(" await");
        }
        p.print_soft_space();
        p.print_ascii_byte(b'(');
        // A `for...of` head may not start with the `let` token (`for ((let.x) of y)`),
        // nor be the bare identifier `async` (`for ((async) of y)`, unless `await`).
        let wrap = for_of_head_starts_with_let(&self.left, p)
            || (!self.r#await
                && matches!(&self.left, ForStatementLeft::AssignmentTargetIdentifier(id) if p.get_identifier_reference_name(id) == "async"));
        p.wrap(wrap, |p| self.left.print(p, ctx));
        p.print_soft_space_after_comments();
        p.print_space_before_identifier();
        p.print_str("of");
        p.print_soft_space();
        p.print_control_flow_expression(&self.right, Precedence::Comma);
        p.print_ascii_byte(b')');
        p.print_body(&self.body, ctx);
    }
}

impl Gen for ForStatementInit<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_inline_leading_comments(self.node_id());
        match self {
            Self::VariableDeclaration(var) => var.print(p, ctx),
            _ => self.to_expression().print_expr(p, Precedence::Lowest, ctx),
        }
        p.print_inline_trailing_comments(self.node_id());
    }
}

impl Gen for ForStatementLeft<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_inline_leading_comments(self.node_id());
        match self {
            ForStatementLeft::VariableDeclaration(var) => var.print(p, ctx),
            match_assignment_target!(ForStatementLeft) => {
                self.to_assignment_target().print(p, ctx);
            }
        }
        p.print_inline_trailing_comments(self.node_id());
    }
}

impl GenStatement for WhileStatement<'_> {
    fn gen_statement(&self, p: &mut Codegen, ctx: Context) {
        p.print_indent();
        p.print_space_before_identifier();
        p.add_source_mapping(self.span);
        p.print_str("while");
        p.print_soft_space();
        p.print_ascii_byte(b'(');
        p.print_control_flow_expression(&self.test, Precedence::Lowest);
        p.print_ascii_byte(b')');
        p.print_body(&self.body, ctx);
    }
}

impl GenStatement for DoWhileStatement<'_> {
    fn gen_statement(&self, p: &mut Codegen, ctx: Context) {
        p.print_indent();
        p.print_space_before_identifier();
        p.add_source_mapping(self.span);
        p.print_str("do");
        match &self.body {
            Statement::BlockStatement(block) => {
                p.print_soft_space();
                p.print_block_statement(block, ctx);
                p.print_inline_trailing_comments(block.node_id());
                p.print_soft_space_after_comments();
            }
            Statement::EmptyStatement(s) => {
                p.print_empty_body(s, true);
                p.print_statement_newline();
                p.print_indent();
            }
            _ => {
                p.print_soft_newline();
                p.indent();
                self.body.print(p, ctx);
                p.print_semicolon_if_needed();
                p.dedent();
                p.print_indent();
            }
        }
        p.print_str("while");
        p.print_soft_space();
        p.print_ascii_byte(b'(');
        p.print_control_flow_expression(&self.test, Precedence::Lowest);
        p.print_ascii_byte(b')');
        p.print_semicolon_after_statement();
    }
}

impl GenStatement for EmptyStatement {
    fn gen_statement(&self, p: &mut Codegen, _ctx: Context) {
        p.print_indent();
        p.add_source_mapping(self.span);
        p.print_semicolon();
    }
}

impl GenStatement for ContinueStatement<'_> {
    fn gen_statement(&self, p: &mut Codegen, ctx: Context) {
        p.print_indent();
        p.print_space_before_identifier();
        p.add_source_mapping(self.span);
        p.print_str("continue");
        if let Some(label) = &self.label {
            p.print_soft_space();
            label.print(p, ctx);
        }
        p.print_semicolon_after_statement();
    }
}

impl GenStatement for BreakStatement<'_> {
    fn gen_statement(&self, p: &mut Codegen, ctx: Context) {
        p.print_indent();
        p.print_space_before_identifier();
        p.add_source_mapping(self.span);
        p.print_str("break");
        if let Some(label) = &self.label {
            p.print_soft_space();
            label.print(p, ctx);
        }
        p.print_semicolon_after_statement();
    }
}

impl GenStatement for SwitchStatement<'_> {
    fn gen_statement(&self, p: &mut Codegen, ctx: Context) {
        p.print_indent();
        p.print_space_before_identifier();
        p.add_source_mapping(self.span);
        p.print_str("switch");
        p.print_soft_space();
        p.print_ascii_byte(b'(');
        p.print_control_flow_expression(&self.discriminant, Precedence::Lowest);
        p.print_ascii_byte(b')');
        p.print_soft_space();
        let first = self.cases.first().map(GetNodeId::node_id);
        p.print_braced_body(self.node_id(), self.span, first, |p| {
            for case in &self.cases {
                case.print(p, ctx);
            }
        });
        p.needs_semicolon = false;
    }
}

impl Gen for SwitchCase<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_semicolon_if_needed();
        p.print_leading_comments(self.node_id());
        p.print_indent();
        p.add_source_mapping(self.span);
        match &self.test {
            Some(test) => {
                p.print_str("case");
                p.print_soft_space();
                p.print_control_flow_expression(test, Precedence::Lowest);
            }
            None => p.print_str("default"),
        }
        p.print_inline_dangling_comments(self.node_id());
        p.print_colon();

        if let [stmt] = self.consequent.as_slice() {
            p.print_body(stmt, ctx);
        } else if let Some((last, rest)) = self.consequent.split_last() {
            p.print_soft_newline();
            p.indent();
            p.print_stmts(rest, ctx);
            p.print_semicolon_if_needed();
            // After DCE flattens a block, standalone trailing comments reparse at case level.
            let trailing = p.take_comments(last.node_id(), Slot::Trailing);
            last.gen_statement(p, ctx);
            p.dedent();
            if let Some(comments) = trailing {
                p.print_statement_comment_group(&comments);
            }
        }
        p.print_statement_trailing_comments(self.node_id());
        p.print_statement_newline();
    }
}

impl GenStatement for ReturnStatement<'_> {
    fn gen_statement(&self, p: &mut Codegen, _ctx: Context) {
        p.print_indent();
        p.print_space_before_identifier();
        p.add_source_mapping(self.span);
        p.print_str("return");
        let trailing = p.take_return_operand_line_comment(self);
        if let Some(arg) = &self.argument {
            p.print_soft_space();
            p.print_restricted_argument(arg, Precedence::Lowest, Context::empty());
        }
        p.print_inline_dangling_comments(self.node_id());
        p.print_semicolon_after_statement();
        if let Some(comment) = trailing {
            p.print_statement_comment_group(&[comment]);
        }
    }
}

impl Codegen<'_> {
    fn take_return_operand_line_comment(&mut self, stmt: &ReturnStatement<'_>) -> Option<Comment> {
        if !self.has_any_comments_in_slot(Slot::Trailing) {
            return None;
        }
        // Stop at the first trailing comment so we never move a comment past another one.
        let arg = self.unwrap_until_trailing_comment(stmt.argument.as_ref()?);
        let right = match arg {
            Expression::BinaryExpression(expr) => &expr.right,
            Expression::LogicalExpression(expr) => &expr.right,
            Expression::PrivateInExpression(expr) => &expr.right,
            _ => return None,
        };
        let right = self.unwrap_until_trailing_comment(right);
        if !self.has_trailing_comments(right.node_id())
            || self.has_trailing_comments(arg.node_id())
            || self.has_dangling_comments(stmt.node_id())
            || self.has_trailing_comments(stmt.node_id())
        {
            return None;
        }
        let id = right.node_id();
        let [comment] = self.comments.get(&(id, Slot::Trailing))?.as_slice() else { return None };
        if !comment.is_line() || comment.preceded_by_newline() {
            return None;
        }
        self.take_comments(id, Slot::Trailing)?.pop()
    }

    fn unwrap_until_trailing_comment<'b>(
        &self,
        mut expr: &'b Expression<'b>,
    ) -> &'b Expression<'b> {
        while let Expression::ParenthesizedExpression(paren) = expr {
            if self.has_trailing_comments(expr.node_id()) {
                break;
            }
            expr = &paren.expression;
        }
        expr
    }
}

impl GenStatement for LabeledStatement<'_> {
    fn gen_statement(&self, p: &mut Codegen, ctx: Context) {
        if !p.options.minify && (p.indent > 0 || p.print_next_indent_as_space) {
            p.print_indent();
        }
        p.print_space_before_identifier();
        p.add_source_mapping(self.span);
        self.label.print(p, ctx);
        p.print_colon();
        p.print_body(&self.body, ctx);
    }
}

impl GenStatement for TryStatement<'_> {
    fn gen_statement(&self, p: &mut Codegen, ctx: Context) {
        p.print_indent();
        p.print_space_before_identifier();
        p.add_source_mapping(self.span);
        p.print_str("try");
        p.print_soft_space();
        p.print_block_statement(&self.block, ctx);
        p.print_inline_trailing_comments(self.block.node_id());
        if let Some(handler) = &self.handler {
            handler.r#gen(p, ctx);
            if self.finalizer.is_none() {
                // If compression removed `finally`, the comment now trails the whole statement.
                p.print_statement_trailing_comments(handler.node_id());
                return;
            }
            p.print_inline_trailing_comments(handler.node_id());
        }
        if let Some(finalizer) = &self.finalizer {
            p.print_soft_space_after_comments();
            p.print_str("finally");
            p.print_soft_space();
            p.print_block_statement(finalizer, ctx);
        }
    }
}

impl Gen for CatchClause<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_soft_space_after_comments();
        p.print_inline_leading_comments(self.node_id());
        p.print_str("catch");
        p.print_inline_dangling_comments(self.node_id());
        if let Some(param) = &self.param {
            p.print_soft_space_after_comments();
            p.print_ascii_byte(b'(');
            p.print_inline_leading_comments(param.node_id());
            param.pattern.print(p, ctx);
            if let Some(type_annotation) = &param.type_annotation {
                p.print_type_annotation(type_annotation, ctx);
            }
            p.print_inline_trailing_comments(param.node_id());
            p.print_ascii_byte(b')');
        }
        p.print_soft_space_before_comments(self.body.node_id());
        p.print_block_statement(&self.body, ctx);
    }
}

impl GenStatement for ThrowStatement<'_> {
    fn gen_statement(&self, p: &mut Codegen, _ctx: Context) {
        p.print_indent();
        p.print_space_before_identifier();
        p.add_source_mapping(self.span);
        p.print_str("throw");
        p.print_soft_space();
        p.print_restricted_argument(&self.argument, Precedence::Lowest, Context::empty());
        p.print_inline_dangling_comments(self.node_id());
        p.print_semicolon_after_statement();
    }
}

impl GenStatement for WithStatement<'_> {
    fn gen_statement(&self, p: &mut Codegen, ctx: Context) {
        p.print_indent();
        p.print_space_before_identifier();
        p.add_source_mapping(self.span);
        p.print_str("with");
        p.print_ascii_byte(b'(');
        p.print_control_flow_expression(&self.object, Precedence::Lowest);
        p.print_ascii_byte(b')');
        p.print_body(&self.body, ctx);
    }
}

impl GenStatement for DebuggerStatement {
    fn gen_statement(&self, p: &mut Codegen, _ctx: Context) {
        p.print_indent();
        p.print_space_before_identifier();
        p.add_source_mapping(self.span);
        p.print_str("debugger");
        p.print_semicolon_after_statement();
    }
}

impl Gen for VariableDeclaration<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.add_source_mapping(self.span);
        p.print_space_before_identifier();
        if self.declare {
            p.print_str("declare ");
        }

        p.print_str(self.kind.as_str());
        if !self.declarations.is_empty() {
            p.print_soft_space();
        }
        if !p.comments.is_empty()
            && self.kind.is_using()
            && let Some(first) = self.declarations.first()
        {
            // A newline here turns the using declaration into separate statements.
            p.print_dangling_comments_before_token(self.node_id());
            p.print_leading_comments_before_token(first.node_id());
        } else {
            p.print_dangling_operand_comments(self.node_id());
        }
        p.print_list(&self.declarations, ctx);
    }
}

impl Gen for VariableDeclarator<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        if !p.comments.is_empty() {
            p.print_inline_leading_comments(self.node_id());
        }
        self.id.print(p, ctx);
        if self.definite {
            p.print_ascii_byte(b'!');
        }
        if let Some(type_annotation) = &self.type_annotation {
            p.print_type_annotation(type_annotation, ctx);
        }
        if let Some(init) = &self.init {
            p.print_soft_space();
            p.print_equal();
            p.print_soft_space();
            if !p.try_print_parenthesized_value(init, ctx) {
                if !p.comments.is_empty()
                    && !matches!(init.without_parentheses(), Expression::ObjectExpression(_))
                {
                    p.print_leading_comments_before_expression(init);
                }
                init.print_expr(p, Precedence::Comma, ctx);
            }
        }
        p.print_inline_trailing_comments(self.node_id());
    }
}

impl Gen for Function<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        let n = p.code_len();
        let wrap = self.is_expression()
            && ((p.start_of_stmt == n || p.start_of_default_export == n) || self.pife);
        let ctx = ctx.and_forbid_call(false);
        p.wrap(wrap, |p| {
            // `pife` wrap: emit leading comments inside the `(`, so the
            // source position `(/* c */ function …)` is preserved.
            if self.pife {
                p.print_inline_leading_comments(self.node_id());
            }
            p.print_space_before_identifier();
            p.add_source_mapping(self.span);
            if self.declare {
                p.print_str("declare ");
            }
            if self.r#async {
                p.print_str("async ");
            }
            // A generator can have a line comment before `*`. It cannot go after `async`.
            if !self.generator {
                p.print_dangling_comments_before_token(self.node_id());
            }
            p.print_str("function");
            if self.generator {
                p.print_inline_dangling_comments(self.node_id());
                p.print_ascii_byte(b'*');
                p.print_soft_space();
            }
            if let Some(id) = &self.id {
                p.print_space_before_identifier();
                p.print_with_inline_comments(id, ctx);
            }
            p.print_function_signature_and_body(self, ctx);
            if self.body.is_none() {
                p.print_semicolon();
            }
            if self.pife {
                p.print_inline_trailing_comments(self.node_id());
            }
        });
    }
}

impl Gen for FunctionBody<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_inline_leading_comments(self.node_id());
        let dangling = p.take_comments(self.node_id(), Slot::Dangling);
        let single_line = self.is_empty()
            && dangling.as_ref().is_none_or(|comments| {
                comments.iter().all(|comment| !comment.has_newlines_around() && !comment.is_line())
            });
        let first = self
            .directives
            .first()
            .map(GetNodeId::node_id)
            .or_else(|| self.statements.first().map(GetNodeId::node_id));
        p.print_curly_braces(self.span, single_line, first, |p| {
            p.print_directives_and_statements(&self.directives, &self.statements, ctx);
            if let Some(comments) = dangling {
                if single_line {
                    p.print_comments(&comments);
                    p.clear_pending_indent_space();
                } else {
                    p.print_standalone_comments(&comments);
                }
            }
        });
        p.needs_semicolon = false;
    }
}

impl Gen for FormalParameter<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        if !p.comments.is_empty() {
            p.print_inline_leading_comments(self.node_id());
        }
        p.add_source_mapping(self.span);
        p.print_decorators(&self.decorators, ctx);
        if let Some(accessibility) = self.accessibility {
            p.print_space_before_identifier();
            p.print_str(accessibility.as_str());
            p.print_soft_space();
        }
        if self.r#override {
            p.print_space_before_identifier();
            p.print_str("override");
            p.print_soft_space();
        }
        p.print_dangling_comments_before_token(self.node_id());
        if self.readonly {
            p.print_space_before_identifier();
            p.print_str("readonly");
            p.print_soft_space();
        }
        self.pattern.print(p, ctx);
        if self.optional {
            p.print_ascii_byte(b'?');
        }
        if let Some(type_annotation) = &self.type_annotation {
            p.print_type_annotation(type_annotation, ctx);
        }
        if let Some(init) = &self.initializer {
            p.print_initializer(init, ctx);
        }
        p.print_inline_trailing_comments(self.node_id());
    }
}

impl Gen for FormalParameterRest<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_inline_leading_comments(self.node_id());
        p.add_source_mapping(self.span);
        p.print_decorators(&self.decorators, ctx);
        p.print_binding_rest_element(&self.rest, self.span, ctx);
        if let Some(type_annotation) = &self.type_annotation {
            p.print_type_annotation(type_annotation, ctx);
        }
        p.print_inline_trailing_comments(self.node_id());
    }
}

impl Codegen<'_> {
    fn print_function_signature_and_body(&mut self, func: &Function<'_>, ctx: Context) {
        if let Some(type_parameters) = &func.type_parameters {
            type_parameters.print(self, ctx);
        }
        self.print_parameters(&func.params, func.this_param.as_deref(), ctx);
        if let Some(return_type) = &func.return_type {
            self.print_type_annotation(return_type, ctx);
        }
        if let Some(body) = &func.body {
            self.print_soft_space_after_comments();
            body.print(self, ctx);
        }
    }

    fn print_parameters(
        &mut self,
        params: &FormalParameters<'_>,
        this_param: Option<&TSThisParameter<'_>>,
        ctx: Context,
    ) {
        self.print_comments_before_punctuation(params.node_id());
        self.print_ascii_byte(b'(');
        if let Some(this_param) = this_param {
            this_param.print(self, ctx);
            if !params.is_empty() || params.rest.is_some() {
                self.print_comma_and_soft_space();
            }
        }
        params.print(self, ctx);
        self.print_ascii_byte(b')');
        self.print_inline_trailing_comments(params.node_id());
    }
}

impl Gen for FormalParameters<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_list(&self.items, ctx);
        if let Some(rest) = &self.rest {
            if !self.items.is_empty() {
                p.print_comma_and_soft_space();
            }
            rest.print(p, ctx);
        }
        if self.is_empty() {
            p.print_dangling_comments(self.node_id());
        } else {
            p.print_dangling_comments_after_token(self.node_id());
        }
    }
}

impl Codegen<'_> {
    pub(super) fn print_module_string(&mut self, string: &StringLiteral<'_>) {
        self.print_inline_leading_comments(string.node_id());
        self.print_string_literal(string, false);
        self.print_inline_trailing_comments(string.node_id());
    }

    fn print_empty_braces_with_comments(&mut self, id: NodeId) {
        self.print_ascii_byte(b'{');
        if let Some(comments) = self.take_comments(id, Slot::Dangling) {
            self.print_after_token(&comments);
            self.print_soft_space_after_comments();
        }
        self.print_ascii_byte(b'}');
    }

    // Shortening `x as x` or `x: x` would lose comments on either side of the separator.
    fn has_comments_between(&self, left: NodeId, right: NodeId) -> bool {
        self.has_trailing_comments(left) || self.has_leading_comments(right)
    }

    fn print_export_expression(&mut self, expr: &Expression<'_>, ctx: Context) {
        // A sequence needs parentheses here even when the parser stripped them.
        // Keep the comment inside so it stays on the sequence when reparsed.
        if matches!(expr, Expression::SequenceExpression(_))
            && let Some(comments) = self.take_comments(expr.node_id(), Slot::Trailing)
        {
            self.print_ascii_byte(b'(');
            expr.print_expr(self, Precedence::Lowest, ctx);
            self.print_after_token(&comments);
            self.print_ascii_byte(b')');
        } else {
            expr.print_expr(self, Precedence::Comma, ctx);
            self.print_inline_trailing_comments(expr.node_id());
        }
    }
}

impl GenStatement for ImportDeclaration<'_> {
    fn gen_statement(&self, p: &mut Codegen, ctx: Context) {
        p.print_indent();
        p.add_source_mapping(self.span);
        p.print_space_before_identifier();
        p.print_str("import");
        if self.import_kind.is_type() {
            p.print_str(" type");
        }
        if let Some(phase) = self.phase {
            p.print_hard_space();
            p.print_str(phase.as_str());
        }
        let has_empty_specifiers =
            self.specifiers.as_ref().is_some_and(|specifiers| specifiers.is_empty());
        if let Some(specifiers) = &self.specifiers {
            if has_empty_specifiers {
                p.print_soft_space();
                p.print_empty_braces_with_comments(self.node_id());
                p.print_soft_space();
            }

            let mut in_block = false;
            for (index, specifier) in specifiers.iter().enumerate() {
                match specifier {
                    ImportDeclarationSpecifier::ImportDefaultSpecifier(spec) => {
                        if in_block {
                            p.print_soft_space();
                            p.print_str("},");
                            in_block = false;
                        } else if index == 0 {
                            p.print_hard_space();
                        } else {
                            p.print_comma_and_soft_space();
                        }
                        p.print_inline_leading_comments(spec.node_id());
                        spec.local.print(p, ctx);
                        p.print_inline_trailing_comments(spec.node_id());
                        if index == specifiers.len() - 1 {
                            p.print_hard_space();
                        }
                    }
                    ImportDeclarationSpecifier::ImportNamespaceSpecifier(spec) => {
                        if in_block {
                            p.print_soft_space();
                            p.print_str("},");
                            in_block = false;
                        } else if index == 0 {
                            p.print_soft_space();
                        } else {
                            p.print_comma_and_soft_space();
                        }
                        p.print_inline_leading_comments(spec.node_id());
                        p.print_ascii_byte(b'*');
                        p.print_dangling_comments_after_token(spec.node_id());
                        p.print_soft_space_after_comments();
                        p.print_str("as ");
                        p.print_inline_leading_comments(spec.local.node_id());
                        spec.local.print(p, ctx);
                        p.print_inline_trailing_comments(spec.node_id());
                        p.print_hard_space();
                    }
                    ImportDeclarationSpecifier::ImportSpecifier(spec) => {
                        if in_block {
                            p.print_comma_and_soft_space();
                        } else {
                            if index != 0 {
                                p.print_comma();
                            }
                            in_block = true;
                            p.print_soft_space();
                            p.print_ascii_byte(b'{');
                            p.print_soft_space();
                        }

                        p.print_inline_leading_comments(spec.node_id());
                        if spec.import_kind.is_type() {
                            p.print_str("type ");
                        }
                        p.print_inline_leading_comments(spec.imported.node_id());
                        let alias = get_module_export_name(&spec.imported, p)
                            != p.get_binding_identifier_name(&spec.local)
                            || p.has_comments_between(
                                spec.imported.node_id(),
                                spec.local.node_id(),
                            );
                        if !alias && matches!(spec.imported, ModuleExportName::StringLiteral(_)) {
                            spec.local.print(p, ctx);
                        } else {
                            spec.imported.print(p, ctx);
                        }
                        if alias {
                            p.print_inline_trailing_comments(spec.imported.node_id());
                            p.print_soft_space_after_comments();
                            p.print_space_before_identifier();
                            p.print_str("as");
                            p.print_soft_space();
                            p.print_inline_leading_comments(spec.local.node_id());
                            spec.local.print(p, ctx);
                        }
                        p.print_inline_trailing_comments(spec.node_id());
                    }
                }
            }
            if in_block {
                p.print_soft_space_after_comments();
                p.print_ascii_byte(b'}');
                p.print_soft_space();
            }
            p.print_str("from");
        }
        p.print_soft_space();
        p.print_module_string(&self.source);
        if let Some(with_clause) = &self.with_clause {
            if has_empty_specifiers {
                p.print_hard_space();
            } else {
                p.print_soft_space_after_comments();
            }
            with_clause.print(p, ctx);
        }
        p.print_semicolon_after_statement();
    }
}

impl Gen for WithClause<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.add_source_mapping(self.span);
        p.print_str(self.keyword.as_str());
        if let Some(comments) = p.take_comments(self.node_id(), Slot::Leading) {
            p.print_after_token(&comments);
        }
        p.print_soft_space_after_comments();
        p.add_source_mapping(self.span);
        if self.with_entries.is_empty() {
            p.print_empty_braces_with_comments(self.node_id());
        } else {
            p.print_ascii_byte(b'{');
            p.print_soft_space();
            p.print_list(&self.with_entries, ctx);
            p.print_soft_space_after_comments();
            p.print_ascii_byte(b'}');
        }
        p.print_inline_trailing_comments(self.node_id());
    }
}

impl Gen for ImportAttribute<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_inline_leading_comments(self.node_id());
        self.key.print(p, ctx);
        p.print_inline_trailing_comments(self.key.node_id());
        p.print_colon();
        p.print_soft_space();
        p.print_module_string(&self.value);
        p.print_inline_trailing_comments(self.node_id());
    }
}

impl Gen for ImportAttributeKey<'_> {
    fn r#gen(&self, p: &mut Codegen, _ctx: Context) {
        match self {
            ImportAttributeKey::Identifier(identifier) => {
                p.print_name(identifier.name.as_str());
            }
            ImportAttributeKey::StringLiteral(literal) => {
                p.print_string_literal(literal, false);
            }
        }
    }
}

impl GenStatement for ExportDeclaration<'_> {
    fn gen_statement(&self, p: &mut Codegen, ctx: Context) {
        if let Declaration::FunctionDeclaration(func) = &self.declaration
            && func.pure
            && p.options.print_annotation_comment()
        {
            p.print_annotation_comment(func.node_id(), AnnotationKind::NoSideEffects, true);
        }
        p.print_indent();
        p.add_source_mapping(self.span);
        p.print_str("export");
        let decl = &self.declaration;
        // A decorated class starts with `@`, so no space is needed after `export`.
        if matches!(decl, Declaration::ClassDeclaration(c) if !c.decorators.is_empty()) {
            p.print_soft_space();
        } else {
            p.print_hard_space();
        }
        if !p.comments.is_empty() {
            p.print_inline_leading_comments(decl.node_id());
        }
        match decl {
            Declaration::VariableDeclaration(decl) => decl.print(p, ctx),
            Declaration::FunctionDeclaration(decl) => decl.print(p, ctx),
            Declaration::ClassDeclaration(decl) => decl.print(p, ctx),
            Declaration::TSExternalModuleDeclaration(decl) => decl.print(p, ctx),
            Declaration::TSNamespaceDeclaration(decl) => decl.print(p, ctx),
            Declaration::TSGlobalDeclaration(decl) => decl.print(p, ctx),
            Declaration::TSTypeAliasDeclaration(decl) => decl.print(p, ctx),
            Declaration::TSInterfaceDeclaration(decl) => decl.print(p, ctx),
            Declaration::TSEnumDeclaration(decl) => decl.print(p, ctx),
            Declaration::TSImportEqualsDeclaration(decl) => decl.print(p, ctx),
        }
        if matches!(
            decl,
            Declaration::VariableDeclaration(_)
                | Declaration::TSTypeAliasDeclaration(_)
                | Declaration::TSImportEqualsDeclaration(_)
        ) {
            p.print_semicolon_after_statement();
        } else {
            p.needs_semicolon = false;
        }
    }
}

impl GenStatement for ExportNamedDeclaration<'_> {
    fn gen_statement(&self, p: &mut Codegen, ctx: Context) {
        gen_export_specifiers(
            p,
            ctx,
            self.node_id(),
            self.span,
            self.export_kind,
            &self.specifiers,
        );
        p.print_semicolon_after_statement();
    }
}

impl GenStatement for ExportFromDeclaration<'_> {
    fn gen_statement(&self, p: &mut Codegen, ctx: Context) {
        gen_export_specifiers(
            p,
            ctx,
            self.node_id(),
            self.span,
            self.export_kind,
            &self.specifiers,
        );
        p.print_soft_space();
        p.print_str("from");
        p.print_soft_space();
        p.print_module_string(&self.source);
        if let Some(with_clause) = &self.with_clause {
            p.print_soft_space_after_comments();
            with_clause.print(p, ctx);
        }
        p.print_semicolon_after_statement();
    }
}

fn gen_export_specifiers(
    p: &mut Codegen,
    ctx: Context,
    id: NodeId,
    span: Span,
    export_kind: ImportOrExportKind,
    specifiers: &[ExportSpecifier<'_>],
) {
    p.print_indent();
    p.add_source_mapping(span);
    p.print_str("export");
    if export_kind.is_type() {
        p.print_hard_space();
        p.print_str("type");
    }
    p.print_soft_space();
    if specifiers.is_empty() {
        p.print_empty_braces_with_comments(id);
    } else {
        p.print_ascii_byte(b'{');
        p.print_soft_space();
        p.print_list(specifiers, ctx);
        p.print_soft_space_after_comments();
        p.print_ascii_byte(b'}');
    }
}

impl GenStatement for TSExportAssignment<'_> {
    fn gen_statement(&self, p: &mut Codegen, ctx: Context) {
        p.print_indent();
        p.print_str("export = ");
        p.print_leading_comments_before_expression(&self.expression);
        p.print_export_expression(&self.expression, ctx);
        p.print_semicolon_after_statement();
    }
}

impl GenStatement for TSNamespaceExportDeclaration<'_> {
    fn gen_statement(&self, p: &mut Codegen, ctx: Context) {
        p.print_indent();
        p.print_str("export as namespace ");
        p.print_with_inline_comments(&self.id, ctx);
        p.print_semicolon_after_statement();
    }
}

/// Get a module export name for comparison.
///
/// Compares as a [`JSStr`], so a string name never needs conversion to UTF-8.
fn get_module_export_name<'a>(
    module_export_name: &ModuleExportName<'a>,
    p: &Codegen<'a>,
) -> JSStr<'a> {
    match module_export_name {
        ModuleExportName::IdentifierName(ident) => JSStr::from(ident.name),
        ModuleExportName::IdentifierReference(ident) => {
            JSStr::from(p.get_identifier_reference_name(ident))
        }
        ModuleExportName::StringLiteral(literal) => literal.value,
    }
}

impl Gen for ExportSpecifier<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_inline_leading_comments(self.node_id());
        if self.export_kind.is_type() {
            p.print_str("type ");
        }
        p.print_inline_leading_comments(self.local.node_id());
        self.local.print(p, ctx);
        if get_module_export_name(&self.local, p) != get_module_export_name(&self.exported, p)
            || p.has_comments_between(self.local.node_id(), self.exported.node_id())
        {
            p.print_inline_trailing_comments(self.local.node_id());
            p.print_soft_space_after_comments();
            p.print_space_before_identifier();
            p.print_str("as");
            p.print_soft_space();
            p.print_inline_leading_comments(self.exported.node_id());
            self.exported.print(p, ctx);
        }
        p.print_inline_trailing_comments(self.node_id());
    }
}

impl Gen for ModuleExportName<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        match self {
            Self::IdentifierName(ident) => ident.print(p, ctx),
            Self::IdentifierReference(ident) => ident.print(p, ctx),
            Self::StringLiteral(literal) => p.print_string_literal(literal, false),
        }
    }
}

impl GenStatement for ExportAllDeclaration<'_> {
    fn gen_statement(&self, p: &mut Codegen, ctx: Context) {
        p.print_indent();
        p.add_source_mapping(self.span);
        p.print_str("export");
        if self.export_kind.is_type() {
            p.print_str(" type");
        }
        p.print_soft_space();
        p.print_ascii_byte(b'*');

        if let Some(exported) = &self.exported {
            p.print_dangling_comments_after_token(self.node_id());
            p.print_soft_space_after_comments();
            p.print_str("as");
            p.print_soft_space();
            p.print_with_inline_comments(exported, ctx);
            p.print_hard_space();
        } else {
            p.print_soft_space();
        }

        p.print_str("from");
        p.print_soft_space();
        p.print_module_string(&self.source);
        if let Some(with_clause) = &self.with_clause {
            p.print_hard_space();
            with_clause.print(p, ctx);
        }
        p.print_semicolon_after_statement();
    }
}

impl GenStatement for ExportDefaultDeclaration<'_> {
    fn gen_statement(&self, p: &mut Codegen, ctx: Context) {
        if let ExportDefaultDeclarationKind::FunctionDeclaration(func) = &self.declaration
            && func.pure
            && p.options.print_annotation_comment()
        {
            p.print_annotation_comment(func.node_id(), AnnotationKind::NoSideEffects, true);
        }
        p.print_indent();
        p.add_source_mapping(self.span);
        p.print_str("export default");
        p.print_soft_space();
        self.declaration.gen_statement(p, ctx);
    }
}
impl GenStatement for ExportDefaultDeclarationKind<'_> {
    fn gen_statement(&self, p: &mut Codegen, ctx: Context) {
        if !p.comments.is_empty() {
            p.print_inline_leading_comments(self.node_id());
        }
        match self {
            Self::FunctionDeclaration(func) => func.print(p, ctx),
            Self::ClassDeclaration(class) => class.print(p, ctx),
            Self::TSInterfaceDeclaration(interface) => interface.print(p, ctx),
            _ => {
                p.start_of_default_export = p.code_len();
                p.print_export_expression(self.to_expression(), Context::empty());
                p.print_semicolon_after_statement();
            }
        }
    }
}

impl GenExpr for Expression<'_> {
    fn gen_expr(&self, p: &mut Codegen, precedence: Precedence, ctx: Context) {
        match self {
            // Most common expressions first (identifiers, member access, calls)
            Self::Identifier(ident) => ident.print(p, ctx),
            Self::StaticMemberExpression(expr) => expr.gen_expr(p, precedence, ctx),
            Self::ComputedMemberExpression(expr) => expr.gen_expr(p, precedence, ctx),
            Self::CallExpression(expr) => expr.gen_expr(p, precedence, ctx),
            // Literals (very common)
            Self::NumericLiteral(lit) => lit.gen_expr(p, precedence, ctx),
            Self::StringLiteral(lit) => lit.print(p, ctx),
            Self::BooleanLiteral(lit) => lit.print(p, ctx),
            Self::NullLiteral(lit) => lit.print(p, ctx),
            // Binary and logical operations (common)
            Self::BinaryExpression(expr) => expr.gen_expr(p, precedence, ctx),
            Self::LogicalExpression(expr) => expr.gen_expr(p, precedence, ctx),
            // Object and array literals (common)
            Self::ObjectExpression(expr) => expr.gen_expr(p, precedence, ctx),
            Self::ArrayExpression(expr) => expr.print(p, ctx),
            // Assignment and update (common)
            Self::AssignmentExpression(expr) => expr.gen_expr(p, precedence, ctx),
            Self::UpdateExpression(expr) => expr.gen_expr(p, precedence, ctx),
            Self::UnaryExpression(expr) => expr.gen_expr(p, precedence, ctx),
            // Conditional and sequence
            Self::ConditionalExpression(expr) => expr.gen_expr(p, precedence, ctx),
            Self::SequenceExpression(expr) => expr.gen_expr(p, precedence, ctx),
            // Function expressions
            Self::ArrowFunctionExpression(func) => {
                if func.pure && p.options.print_annotation_comment() {
                    p.print_annotation_comment(
                        func.node_id(),
                        AnnotationKind::NoSideEffects,
                        false,
                    );
                }
                func.gen_expr(p, precedence, ctx);
            }
            Self::FunctionExpression(func) => {
                if func.pure && p.options.print_annotation_comment() {
                    p.print_annotation_comment(
                        func.node_id(),
                        AnnotationKind::NoSideEffects,
                        false,
                    );
                }
                func.print(p, ctx);
            }
            // This and super
            Self::ThisExpression(expr) => expr.print(p, ctx),
            Self::Super(sup) => sup.print(p, ctx),
            // New expression
            Self::NewExpression(expr) => expr.gen_expr(p, precedence, ctx),
            // Template literals
            Self::TemplateLiteral(literal) => literal.print(p, ctx),
            Self::TaggedTemplateExpression(expr) => expr.gen_expr(p, precedence, ctx),
            // Other literals
            Self::RegExpLiteral(lit) => lit.print(p, ctx),
            Self::BigIntLiteral(lit) => lit.gen_expr(p, precedence, ctx),
            // Class expression
            Self::ClassExpression(expr) => expr.print(p, ctx),
            // Async/await and yield
            Self::AwaitExpression(expr) => expr.gen_expr(p, precedence, ctx),
            Self::YieldExpression(expr) => expr.gen_expr(p, precedence, ctx),
            // Import expression
            Self::ImportExpression(expr) => expr.gen_expr(p, precedence, ctx),
            // Meta property
            Self::ImportMeta(expr) => expr.print(p, ctx),
            Self::NewTarget(expr) => expr.print(p, ctx),
            // Chain expression
            Self::ChainExpression(expr) => expr.gen_expr(p, precedence, ctx),
            // Private field
            Self::PrivateFieldExpression(expr) => expr.gen_expr(p, precedence, ctx),
            Self::PrivateInExpression(expr) => expr.gen_expr(p, precedence, ctx),
            // Parenthesized
            Self::ParenthesizedExpression(e) => e.gen_expr(p, precedence, ctx),
            // JSX (less common in typical JS code)
            Self::JSXElement(el) => print_jsx_expression(el.as_ref(), p, precedence, ctx),
            Self::JSXFragment(frag) => print_jsx_expression(frag.as_ref(), p, precedence, ctx),
            // TypeScript (less common in runtime)
            Self::TSAsExpression(e) => e.gen_expr(p, precedence, ctx),
            Self::TSSatisfiesExpression(e) => e.gen_expr(p, precedence, ctx),
            Self::TSTypeAssertion(e) => e.gen_expr(p, precedence, ctx),
            Self::TSNonNullExpression(e) => e.gen_expr(p, precedence, ctx),
            Self::TSInstantiationExpression(e) => e.gen_expr(p, precedence, ctx),
            // V8 intrinsics (rare)
            Self::V8IntrinsicExpression(e) => e.gen_expr(p, precedence, ctx),
        }
    }
}

impl GenExpr for ParenthesizedExpression<'_> {
    fn gen_expr(&self, p: &mut Codegen, precedence: Precedence, ctx: Context) {
        if !p.comments.is_empty() && p.has_leading_or_trailing_comments(self.expression.node_id()) {
            p.print_parenthesized_expression(&self.expression, ctx - Context::FORBID_IN);
        } else {
            self.expression.print_expr(p, precedence, ctx);
        }
    }
}

impl Codegen<'_> {
    fn print_parenthesized_expression(&mut self, expr: &Expression<'_>, ctx: Context) {
        if crate::comment::is_pife_function(expr) {
            expr.print_expr(self, Precedence::Lowest, ctx);
            return;
        }
        self.print_ascii_byte(b'(');
        self.print_inline_leading_comments(expr.node_id());
        expr.print_expr(self, Precedence::Lowest, ctx);
        self.print_inline_trailing_comments(expr.node_id());
        self.print_ascii_byte(b')');
    }

    fn try_print_parenthesized_value(&mut self, expr: &Expression<'_>, ctx: Context) -> bool {
        if self.comments.is_empty() {
            return false;
        }
        if !self.has_trailing_comments(expr.node_id()) {
            if let Expression::ParenthesizedExpression(paren) = expr
                && (self.has_leading_comments(paren.expression.node_id())
                    || (self.has_leading_comments(expr.node_id())
                        && matches!(
                            paren.expression.without_parentheses(),
                            Expression::ObjectExpression(_)
                        )))
            {
                self.print_inline_leading_comments(expr.node_id());
                self.print_parenthesized_expression(&paren.expression, ctx);
                return true;
            }
            return false;
        }
        self.print_parenthesized_expression(expr, ctx);
        true
    }

    fn print_unary_operand(&mut self, argument: &Expression<'_>, ctx: Context) {
        if !self.try_print_parenthesized_value(argument, ctx) {
            self.print_leading_comments_before_expression(argument);
            argument.print_expr(self, Precedence::Exponentiation, ctx);
        }
    }
}

impl Gen for IdentifierReference<'_> {
    fn r#gen(&self, p: &mut Codegen, _ctx: Context) {
        let name = p.get_identifier_reference_name(self);
        p.print_space_before_identifier();
        p.add_source_mapping_for_name(self.span, name);
        p.print_name(name);
    }
}

impl Gen for IdentifierName<'_> {
    fn r#gen(&self, p: &mut Codegen, _ctx: Context) {
        p.print_space_before_identifier();
        p.add_source_mapping_for_name(self.span, &self.name);
        p.print_name(self.name.as_str());
    }
}

impl Gen for BindingIdentifier<'_> {
    fn r#gen(&self, p: &mut Codegen, _ctx: Context) {
        let name = p.get_binding_identifier_name(self);
        p.print_space_before_identifier();
        p.add_source_mapping_for_name(self.span, name);
        p.print_name(name);
    }
}

impl Gen for LabelIdentifier<'_> {
    fn r#gen(&self, p: &mut Codegen, _ctx: Context) {
        p.print_leading_comments_before_token(self.node_id());
        let name = p.get_label_name(self);
        p.print_space_before_identifier();
        p.add_source_mapping_for_name(self.span, name);
        p.print_name(name);
        p.print_inline_trailing_comments(self.node_id());
    }
}

impl Gen for BooleanLiteral {
    fn r#gen(&self, p: &mut Codegen, _ctx: Context) {
        p.add_source_mapping(self.span);
        p.print_space_before_identifier();
        p.print_str(self.as_str());
    }
}

impl Gen for NullLiteral {
    fn r#gen(&self, p: &mut Codegen, _ctx: Context) {
        p.print_space_before_identifier();
        p.add_source_mapping(self.span);
        p.print_str("null");
    }
}

impl GenExpr for NumericLiteral<'_> {
    fn gen_expr(&self, p: &mut Codegen, precedence: Precedence, ctx: Context) {
        p.add_source_mapping(self.span);
        let value = self.value;
        let typescript = ctx.contains(Context::TYPESCRIPT);
        if typescript && (!value.is_infinite() || self.raw.is_some()) {
            p.print_str(&self.raw_str());
        } else if value.is_nan() {
            p.print_space_before_identifier();
            p.print_str("NaN");
        } else if value.is_infinite() {
            let minify_as_expression = p.options.minify && !typescript;
            let wrap = (minify_as_expression && precedence >= Precedence::Multiply)
                || (value.is_sign_negative() && precedence >= Precedence::Prefix);
            p.wrap(wrap, |p| {
                if value.is_sign_negative() {
                    p.print_space_before_operator(Operator::Unary(UnaryOperator::UnaryNegation));
                    p.print_ascii_byte(b'-');
                } else {
                    p.print_space_before_identifier();
                }
                // A local binding can shadow `Infinity`, and TypeScript literal types require a literal.
                if minify_as_expression {
                    p.print_str("1/0");
                } else {
                    p.print_str("1e400");
                }
            });
        } else if value.is_sign_positive() {
            p.print_space_before_identifier();
            p.print_non_negative_float(value);
        } else if precedence >= Precedence::Prefix {
            p.print_str("(-");
            p.print_non_negative_float(value.abs());
            p.print_ascii_byte(b')');
        } else {
            p.print_space_before_operator(Operator::Unary(UnaryOperator::UnaryNegation));
            p.print_ascii_byte(b'-');
            p.print_non_negative_float(value.abs());
        }
    }
}

impl GenExpr for BigIntLiteral<'_> {
    fn gen_expr(&self, p: &mut Codegen, precedence: Precedence, _ctx: Context) {
        let value = self.value.as_str();
        if value.starts_with('-') {
            if precedence >= Precedence::Prefix {
                p.add_source_mapping(self.span);
                p.print_ascii_byte(b'(');
                p.print_str(value);
                p.print_str("n)");
                return;
            }
            // Printed as-is, starting with `-`, so it must not run into a `-` or `--` printed before it,
            // the same as a negative `NumericLiteral`. `- -1n`, not `--1n`.
            p.print_space_before_operator(Operator::Unary(UnaryOperator::UnaryNegation));
        } else {
            p.print_space_before_identifier();
        }
        p.add_source_mapping(self.span);
        p.print_str(value);
        p.print_ascii_byte(b'n');
    }
}

impl Gen for RegExpLiteral<'_> {
    fn r#gen(&self, p: &mut Codegen, _ctx: Context) {
        p.add_source_mapping(self.span);
        // Avoid forming a single-line comment or "</script" sequence
        let last = p.last_byte();
        if last == Some(b'/')
            || (last == Some(b'<')
                && self
                    .regex
                    .pattern
                    .text
                    .get(..6)
                    .is_some_and(|first_six| first_six.cow_to_ascii_lowercase() == "script"))
        {
            p.print_hard_space();
        }
        p.print_ascii_byte(b'/');
        p.print_regex_pattern(self.regex.pattern.text.as_str());
        p.print_ascii_byte(b'/');
        p.print_str(self.regex.flags.to_inline_string().as_str());
        p.need_space_before_identifier = p.code().len();
    }
}

impl Gen for StringLiteral<'_> {
    fn r#gen(&self, p: &mut Codegen, _ctx: Context) {
        p.print_string_literal(self, true);
    }
}

impl Gen for ThisExpression {
    fn r#gen(&self, p: &mut Codegen, _ctx: Context) {
        p.print_space_before_identifier();
        p.add_source_mapping(self.span);
        p.print_str("this");
    }
}

impl GenExpr for MemberExpression<'_> {
    fn gen_expr(&self, p: &mut Codegen, precedence: Precedence, ctx: Context) {
        match self {
            Self::ComputedMemberExpression(expr) => expr.print_expr(p, precedence, ctx),
            Self::StaticMemberExpression(expr) => expr.print_expr(p, precedence, ctx),
            Self::PrivateFieldExpression(expr) => expr.print_expr(p, precedence, ctx),
        }
    }
}

impl GenExpr for ComputedMemberExpression<'_> {
    fn gen_expr(&self, p: &mut Codegen, _precedence: Precedence, ctx: Context) {
        // `let [` at the start of a statement or `for` head begins a declaration.
        let wrap = self
            .object
            .get_identifier_reference()
            .is_some_and(|r| p.get_identifier_reference_name(r) == "let");
        p.wrap(wrap, |p| {
            p.print_member_object(&self.object, ctx);
        });
        if self.optional {
            p.print_str("?.");
        }
        p.print_dangling_comments_after_token(self.node_id());
        p.print_ascii_byte(b'[');
        p.print_leading_comments_before_expression(&self.expression);
        self.expression.print_expr(p, Precedence::Lowest, Context::empty());
        p.print_inline_trailing_comments(self.expression.node_id());
        p.print_ascii_byte(b']');
    }
}

impl Codegen<'_> {
    #[inline]
    fn print_member_dot(&mut self, id: NodeId, optional: bool, property: NodeId) {
        self.print_dangling_comments_after_token(id);
        if optional {
            self.print_ascii_byte(b'?');
        }
        self.print_ascii_byte(b'.');
        self.print_inline_leading_comments(property);
    }
}

impl GenExpr for StaticMemberExpression<'_> {
    fn gen_expr(&self, p: &mut Codegen, _precedence: Precedence, ctx: Context) {
        p.print_member_object(&self.object, ctx);
        if !self.optional && p.need_space_before_dot == p.code_len() {
            // `0.toExponential()` is invalid, add a space before the dot, `0 .toExponential()` is valid
            p.print_hard_space();
        }
        p.print_member_dot(self.node_id(), self.optional, self.property.node_id());
        // The dot or a comment already separates the property from the object.
        p.add_source_mapping_for_name(self.property.span, &self.property.name);
        p.print_name(self.property.name.as_str());
    }
}

impl GenExpr for PrivateFieldExpression<'_> {
    fn gen_expr(&self, p: &mut Codegen, _precedence: Precedence, ctx: Context) {
        p.print_member_object(&self.object, ctx);
        p.print_member_dot(self.node_id(), self.optional, self.field.node_id());
        self.field.print(p, ctx);
    }
}

/// The span of the node a callee prints first, which is the node that maps the start of a call.
///
/// Member expressions and calls do not map their own span; their first token comes from their
/// object or callee.
fn callee_start_span(callee: &Expression<'_>) -> Span {
    match callee {
        Expression::StaticMemberExpression(e) => callee_start_span(&e.object),
        Expression::ComputedMemberExpression(e) => callee_start_span(&e.object),
        Expression::PrivateFieldExpression(e) => callee_start_span(&e.object),
        Expression::CallExpression(e) => callee_start_span(&e.callee),
        _ => callee.span(),
    }
}

impl GenExpr for CallExpression<'_> {
    fn gen_expr(&self, p: &mut Codegen, precedence: Precedence, ctx: Context) {
        let is_statement = p.start_of_stmt == p.code_len();
        let is_export_default = p.start_of_default_export == p.code_len();
        let mut wrap = precedence >= Precedence::New || ctx.intersects(Context::FORBID_CALL);
        let pure = self.pure && p.options.print_annotation_comment();
        if !wrap
            && pure
            && (precedence >= Precedence::Postfix || p.annotation_breaks_line(self.node_id()))
        {
            wrap = true;
        }

        p.wrap(wrap, |p| {
            let is_arrow_body = p.start_of_arrow_expr == p.code_len();
            if pure {
                p.add_source_mapping(self.span);
                p.print_annotation_comment(self.node_id(), AnnotationKind::Pure, false);
            } else if p.options.source_map_path.is_some()
                && callee_start_span(&self.callee).is_empty()
            {
                // A callee that starts with a generated node, such as a helper reference or
                // `Math` in `Math.pow(a, b)`, prints no mapping at the start of the call. A stack
                // trace reports a call at its callee, so map the call's own span there instead.
                p.add_source_mapping(self.span);
            }
            if is_export_default {
                p.start_of_default_export = p.code_len();
            } else if is_statement {
                p.start_of_stmt = p.code_len();
            } else if is_arrow_body {
                p.start_of_arrow_expr = p.code_len();
            }
            p.print_chain_operand(&self.callee, Context::empty());
            if self.optional {
                p.print_str("?.");
                if !self.arguments.is_empty()
                    && p.has_any_comments_in_slot(Slot::Dangling)
                    && p.comments
                        .get(&(self.node_id(), Slot::Dangling))
                        .is_some_and(|group| !group[0].preceded_by_newline())
                {
                    p.print_dangling_comments_after_token(self.node_id());
                }
            }
            if let Some(type_parameters) = &self.type_arguments {
                type_parameters.print(p, ctx);
            }
            let quoted =
                if p.options.minify { cjs_module_lexer::quoted_argument(self) } else { None };
            p.print_arguments(self.node_id(), self.span, &self.arguments, quoted, ctx);
        });
    }
}

impl Gen for Argument<'_> {
    fn r#gen(&self, p: &mut Codegen, _ctx: Context) {
        let expr = match self {
            Self::SpreadElement(elem) => {
                p.add_source_mapping(elem.span);
                p.print_ellipsis();
                if p.try_print_parenthesized_value(&elem.argument, Context::empty()) {
                    return;
                }
                if !matches!(elem.argument, Expression::SequenceExpression(_)) {
                    p.print_leading_comments_before_expression(&elem.argument);
                }
                &elem.argument
            }
            // The argument list prints trailing comments after the comma.
            Self::JSXElement(el) => return el.print(p, Context::empty()),
            Self::JSXFragment(fragment) => return fragment.print(p, Context::empty()),
            _ => self.to_expression(),
        };
        let mut inner = expr.without_parentheses();
        while let Expression::YieldExpression(yield_expr) = inner
            && let Some(argument) = &yield_expr.argument
        {
            inner = argument.without_parentheses();
        }
        let precedence = if let Expression::AssignmentExpression(assign) = inner
            && assign.left.is_assignment_target_pattern()
        {
            Precedence::Assign
        } else {
            Precedence::Comma
        };
        p.print_call_operand(expr, precedence, Context::empty());
    }
}

impl Gen for ArrayExpressionElement<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        if matches!(self, Self::Elision(_)) {
            if !p.comments.is_empty() && p.has_leading_or_trailing_comments(self.node_id()) {
                p.print_inline_leading_comments_with(self.node_id(), Slot::Trailing);
            }
            return;
        }
        if !p.comments.is_empty() {
            if matches!(self, Self::SequenceExpression(_)) {
                return p.print_parenthesized_expression(self.to_expression(), Context::empty());
            }
            p.print_inline_leading_comments(self.node_id());
        }
        match self {
            Self::SpreadElement(elem) => elem.print(p, ctx),
            _ => self.to_expression().print_expr(p, Precedence::Comma, Context::empty()),
        }
        if !p.comments.is_empty() {
            p.print_inline_trailing_comments(self.node_id());
        }
    }
}

impl Gen for SpreadElement<'_> {
    fn r#gen(&self, p: &mut Codegen, _ctx: Context) {
        p.add_source_mapping(self.span);
        p.print_ellipsis();
        if !p.try_print_parenthesized_value(&self.argument, Context::empty()) {
            p.print_leading_comments_before_expression(&self.argument);
            self.argument.print_expr(p, Precedence::Comma, Context::empty());
        }
    }
}

impl Gen for ArrayExpression<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.add_source_mapping(self.span);
        p.print_ascii_byte(b'[');

        if let Some(last) = self.elements.last() {
            let multiline = self.elements.len() > 2 && !p.options.minify;
            let last_closing_angle = last_closing_angle(p, self.elements.iter().map(element_value));
            if multiline {
                p.indent();
            }
            if last_closing_angle > 0 {
                for (index, element) in self.elements.iter().enumerate() {
                    if index != 0 {
                        p.print_comma();
                    }
                    if multiline {
                        p.print_soft_newline();
                        p.print_indent();
                    } else if index != 0 {
                        p.print_soft_space();
                    }
                    if let Some(value) = element_value(element)
                        && index < last_closing_angle
                        && has_angle(p, value, false)
                    {
                        p.print_inline_leading_comments(element.node_id());
                        let spread = element.is_spread().then(|| element.span());
                        try_print_closed_item(p, value, spread);
                        p.print_inline_trailing_comments(element.node_id());
                    } else {
                        element.print(p, ctx);
                    }
                }
            } else if multiline {
                p.print_multiline_list(&self.elements, ctx);
            } else {
                p.print_list(&self.elements, ctx);
            }
            if matches!(last, ArrayExpressionElement::Elision(_)) {
                p.print_comma();
            }
            p.print_inline_dangling_comments(self.node_id());
            if multiline {
                p.print_soft_newline();
                p.dedent();
                p.print_indent();
            }
        }

        p.add_source_mapping_end(self.span);
        if self.elements.is_empty() {
            p.print_dangling_comments(self.node_id());
        }
        p.print_ascii_byte(b']');
    }
}

impl GenExpr for ObjectExpression<'_> {
    fn gen_expr(&self, p: &mut Codegen, _precedence: Precedence, ctx: Context) {
        let n = p.code_len();
        let len = self.properties.len();
        let is_multi_line = len > 1;
        let has_leading_comments = p.has_leading_comments(self.node_id());
        let wrap = has_leading_comments || p.start_of_stmt == n || p.start_of_arrow_expr == n;
        p.wrap(wrap, |p| {
            // Print comments for lingui https://lingui.dev/ref/macro#definemessage
            // `const message = /*i18n*/ { };`
            if has_leading_comments {
                p.print_leading_comments(self.node_id());
                p.print_indent();
            }
            p.add_source_mapping(self.span);
            p.print_ascii_byte(b'{');
            if is_multi_line {
                p.indent();
            }
            for (i, item) in self.properties.iter().enumerate() {
                if i != 0 {
                    p.print_comma();
                }
                if is_multi_line {
                    if p.has_leading_comments(item.node_id()) {
                        p.print_newline_before(Some(item.node_id()));
                        p.print_leading_comments(item.node_id());
                    } else {
                        p.print_statement_newline();
                    }
                    p.print_indent();
                } else {
                    p.print_soft_space();
                    if let Some(comments) = p.take_comments(item.node_id(), Slot::Leading) {
                        p.print_comments(&comments);
                        p.consume_pending_indent_space();
                    }
                }
                item.print(p, ctx);
                if !p.comments.is_empty() {
                    p.print_inline_trailing_comments(item.node_id());
                }
            }
            if len > 0 {
                p.print_inline_dangling_comments(self.node_id());
            }
            if is_multi_line {
                p.print_soft_newline();
                p.dedent();
                p.print_indent();
            } else if len > 0 {
                p.print_soft_space_after_comments();
            }
            p.add_source_mapping_end(self.span);
            if self.properties.is_empty() {
                p.print_dangling_comments(self.node_id());
            }
            p.print_ascii_byte(b'}');
        });
    }
}

impl Gen for ObjectPropertyKind<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        match self {
            Self::ObjectProperty(prop) => prop.print(p, ctx),
            Self::MethodProperty(prop) => prop.print(p, ctx),
            Self::SpreadProperty(elem) => elem.print(p, ctx),
        }
    }
}

impl Gen for ObjectProperty<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        if matches!(self.value, Expression::FunctionExpression(_)) {
            p.add_source_mapping(self.span);
        }

        let mut shorthand = false;
        let mut computed_proto_key = false;
        if let PropertyKey::StaticIdentifier(key) = &self.key {
            let value_matches_key = matches!(
                self.value.without_parentheses(),
                Expression::Identifier(ident) if key.name == p.get_identifier_reference_name(ident)
            );
            if key.name == "__proto__" {
                shorthand = self.shorthand && value_matches_key;
                // `__proto__: value` would set the prototype instead of defining a property.
                computed_proto_key = self.shorthand && !value_matches_key;
            } else {
                shorthand = value_matches_key;
            }
        }

        let print_key = !shorthand || p.has_trailing_comments(self.key.node_id());
        if print_key {
            if computed_proto_key {
                p.print_ascii_byte(b'[');
                p.add_source_mapping(self.key.span());
                p.print_string("__proto__");
                p.print_ascii_byte(b']');
            } else if p.comments.is_empty()
                || (!self.key.is_computed()
                    && !p.has_dangling_comments(self.node_id())
                    && !p.has_leading_or_trailing_comments(self.key.node_id()))
            {
                self.key.print(p, ctx);
            } else {
                print_signature_key(self.node_id(), &self.key, false, p, ctx);
            }
            p.print_colon();
        }

        p.print_expression_comments(&self.value, print_key);
        if print_key {
            self.value.print_expr(p, Precedence::Comma, Context::empty());
            p.print_inline_trailing_comments(self.value.node_id());
        } else {
            print_shorthand_value(&self.value, p);
            p.print_inline_dangling_comments(self.node_id());
        }
    }
}

// Shorthand requires a bare identifier. Emit trailing comments from the inside out.
fn print_shorthand_value(value: &Expression<'_>, p: &mut Codegen) {
    if let Expression::ParenthesizedExpression(paren) = value {
        print_shorthand_value(&paren.expression, p);
    } else {
        value.print_expr(p, Precedence::Comma, Context::empty());
    }
    p.print_inline_trailing_comments(value.node_id());
}

impl Gen for ObjectMethodProperty<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        let func = &self.value;
        p.add_source_mapping(self.span);
        match self.kind {
            ObjectMethodKind::Method => {}
            ObjectMethodKind::Get => {
                p.print_str("get");
                p.print_soft_space();
            }
            ObjectMethodKind::Set => {
                p.print_str("set");
                p.print_soft_space();
            }
        }
        if func.r#async {
            p.print_space_before_identifier();
            p.print_str("async");
            p.print_soft_space();
        }
        if func.generator {
            p.print_ascii_byte(b'*');
        }
        print_signature_key(self.node_id(), &self.key, false, p, ctx);
        p.print_comments_before_punctuation(func.node_id());
        p.print_function_signature_and_body(func, ctx);
    }
}

impl Gen for PropertyKey<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        match self {
            Self::StaticIdentifier(ident) => ident.print(p, ctx),
            Self::PrivateIdentifier(ident) => ident.print(p, ctx),
            Self::StaticStringLiteral(s) => {
                p.print_string_literal(s, /* allow_backtick */ false);
            }
            Self::StaticNumericLiteral(n) => {
                debug_assert!(
                    n.value.is_sign_positive() && !n.value.is_nan(),
                    "a non-computed numeric property key must be non-negative"
                );
                if n.value.is_infinite() && !ctx.contains(Context::TYPESCRIPT) {
                    p.add_source_mapping(n.span);
                    p.print_space_before_identifier();
                    p.print_str("1e400");
                } else {
                    n.print_expr(p, Precedence::Comma, ctx & Context::TYPESCRIPT);
                }
            }
            Self::StaticBigIntLiteral(n) => n.print_expr(p, Precedence::Comma, Context::empty()),
            _ => {
                p.print_ascii_byte(b'[');
                self.to_expression().print_expr(p, Precedence::Comma, Context::empty());
                p.print_ascii_byte(b']');
            }
        }
    }
}

impl GenExpr for ArrowFunctionExpression<'_> {
    fn gen_expr(&self, p: &mut Codegen, precedence: Precedence, ctx: Context) {
        // Wrap arrows in a `for` init: JavaScriptCore rejects an `in` in their params or block
        // body there (https://bugs.webkit.org/show_bug.cgi?id=313669).
        let wrap = precedence >= Precedence::Assign || self.pife || ctx.forbid_in();
        // Params and body are either wrapped or outside a `for` init, so `in` is allowed.
        let inner_ctx = ctx & Context::FORBID_IN.not();
        p.wrap(wrap, |p| {
            // `pife` wrap: emit leading comments inside the `(`, so the
            // source position `(/* c */ arrow)` is preserved.
            if self.pife {
                p.print_inline_leading_comments(self.node_id());
            }
            if self.r#async {
                p.print_space_before_identifier();
                p.add_source_mapping(self.span);
                p.print_str("async");
                p.print_soft_space();
            }
            if let Some(type_parameters) = &self.type_parameters {
                type_parameters.print(p, ctx);
            }
            if self.r#async && self.type_parameters.is_none() {
                // A line break between async and the parameters changes the parse.
                p.print_leading_comments_after_token(self.params.node_id());
            } else {
                p.print_comments_before_punctuation(self.params.node_id());
            }
            let remove_params_wrap = p.options.minify
                && self.params.items.len() == 1
                && (p.comments.is_empty()
                    || (!p.has_leading_or_trailing_comments(self.params.items[0].node_id())
                        && !p.comments_break_line(self.params.node_id(), Slot::Dangling)))
                && self.params.rest.is_none()
                && self.type_parameters.is_none()
                && self.return_type.is_none()
                && {
                    let param = &self.params.items[0];
                    param.decorators.is_empty()
                        && !param.has_modifier()
                        && param.pattern.is_binding_identifier()
                        && param.type_annotation.is_none()
                        && param.initializer.is_none()
                        && !param.optional
                };
            p.wrap(!remove_params_wrap, |p| {
                self.params.print(p, inner_ctx);
            });
            p.print_inline_trailing_comments(self.params.node_id());
            if let Some(return_type) = &self.return_type {
                p.print_type_annotation(return_type, ctx | Context::ARROW_RETURN);
            }
            p.print_soft_space();
            p.print_str("=>");
            p.print_soft_space();
            match &self.body {
                ArrowFunctionBody::FunctionBody(b) => {
                    b.print(p, inner_ctx);
                }
                expression @ match_expression!(ArrowFunctionBody) => {
                    let expression = expression.to_expression();
                    if !p.try_print_parenthesized_value(expression, inner_ctx) {
                        p.print_leading_comments_before_expression(expression);
                        p.start_of_arrow_expr = p.code_len();
                        expression.print_expr(p, Precedence::Comma, inner_ctx);
                    }
                }
            }
            if self.pife {
                p.print_inline_trailing_comments(self.node_id());
            }
        });
    }
}

impl GenExpr for YieldExpression<'_> {
    fn gen_expr(&self, p: &mut Codegen, precedence: Precedence, ctx: Context) {
        let wrap = precedence >= Precedence::Assign;
        let argument_ctx = if wrap { Context::empty() } else { ctx & Context::FORBID_IN };
        p.wrap(wrap, |p| {
            p.print_space_before_identifier();
            p.add_source_mapping(self.span);
            p.print_str("yield");
            if self.delegate {
                p.print_ascii_byte(b'*');
            }
            if let Some(argument) = self.argument.as_ref() {
                p.print_soft_space();
                if let Some(comments) = p.take_comments(self.node_id(), Slot::Dangling) {
                    // A line break before the star or the operand would end the yield.
                    p.print_ascii_byte(b'(');
                    p.print_expression_comment_groups(argument, false, comments);
                    argument.print_expr(p, Precedence::Lowest, Context::empty());
                    p.print_inline_trailing_comments(argument.node_id());
                    p.print_ascii_byte(b')');
                } else {
                    p.print_restricted_argument(argument, Precedence::Yield, argument_ctx);
                }
            }
            if wrap {
                p.print_inline_trailing_comments(self.node_id());
            }
        });
    }
}

impl GenExpr for UpdateExpression<'_> {
    fn gen_expr(&self, p: &mut Codegen, precedence: Precedence, ctx: Context) {
        let id = self.argument.node_id();
        let wrap_operand = !p.comments.is_empty()
            && (p.has_leading_or_trailing_comments(id) || p.has_dangling_comments(self.node_id()));
        let print_operand = |p: &mut Codegen| {
            if !wrap_operand {
                return self.argument.print_expr(p, self.precedence(), ctx);
            }
            // Keep line breaks inside the operand so they cannot separate a postfix operator.
            p.print_ascii_byte(b'(');
            p.print_inline_leading_comments(id);
            self.argument.print_expr(p, Precedence::Lowest, ctx);
            p.print_inline_trailing_comments(id);
            if !self.prefix {
                p.print_inline_dangling_comments(self.node_id());
            }
            p.print_ascii_byte(b')');
        };
        let operator = self.operator.as_str();
        p.wrap(precedence >= self.precedence(), |p| {
            if self.prefix {
                p.print_space_before_operator(self.operator.into());
                p.add_source_mapping(self.span);
                p.print_str(operator);
                p.prev_op = Some(self.operator.into());
                p.prev_op_end = p.code().len();
                p.print_dangling_operand_comments(self.node_id());
                print_operand(p);
            } else {
                p.add_source_mapping(self.span);
                print_operand(p);
                p.print_space_before_operator(self.operator.into());
                p.print_str(operator);
                p.prev_op = Some(self.operator.into());
                p.prev_op_end = p.code().len();
            }
        });
    }
}

impl GenExpr for UnaryExpression<'_> {
    fn gen_expr(&self, p: &mut Codegen, precedence: Precedence, ctx: Context) {
        p.wrap(precedence >= self.precedence(), |p| {
            let operator = self.operator.as_str();
            if self.operator.is_keyword() {
                p.print_space_before_identifier();
                p.add_source_mapping(self.span);
                p.print_str(operator);
                p.print_soft_space();
            } else {
                p.print_space_before_operator(self.operator.into());
                p.add_source_mapping(self.span);
                p.print_str(operator);
                p.prev_op = Some(self.operator.into());
                p.prev_op_end = p.code().len();
            }
            p.print_unary_operand(&self.argument, ctx);
        });
    }
}

impl GenExpr for BinaryExpression<'_> {
    fn gen_expr(&self, p: &mut Codegen, precedence: Precedence, ctx: Context) {
        BinaryExpressionVisitor::gen_expr(Binaryish::Binary(self), p, precedence, ctx);
    }
}

impl GenExpr for PrivateInExpression<'_> {
    fn gen_expr(&self, p: &mut Codegen, precedence: Precedence, ctx: Context) {
        p.wrap(precedence >= Precedence::Compare || ctx.intersects(Context::FORBID_IN), |p| {
            p.add_source_mapping(self.span);
            self.left.print(p, ctx);
            p.print_inline_trailing_comments(self.left.node_id());
            p.print_soft_space_after_comments();
            p.print_space_before_identifier();
            p.print_str("in ");
            p.print_leading_comments_before_expression(&self.right);
            if p.has_trailing_comments(self.right.node_id()) {
                p.print_parenthesized_expression(&self.right, Context::empty());
            } else {
                self.right.print_expr(p, Precedence::Compare, Context::FORBID_IN);
            }
        });
    }
}

impl GenExpr for LogicalExpression<'_> {
    fn gen_expr(&self, p: &mut Codegen, precedence: Precedence, ctx: Context) {
        BinaryExpressionVisitor::gen_expr(Binaryish::Logical(self), p, precedence, ctx);
    }
}

impl GenExpr for ConditionalExpression<'_> {
    fn gen_expr(&self, p: &mut Codegen, precedence: Precedence, ctx: Context) {
        let mut ctx = ctx;
        let wrap = precedence >= self.precedence();
        if wrap {
            ctx &= Context::FORBID_IN.not();
        }
        p.wrap(wrap, |p| {
            // Keep `as` and `satisfies` expressions grouped as the conditional test. Without
            // parentheses, a regexp consequent such as `(value as Type) ? /x/ : y` fails to
            // reparse.
            let test_precedence = if matches!(
                self.test.without_parentheses(),
                Expression::TSAsExpression(_) | Expression::TSSatisfiesExpression(_)
            ) {
                Precedence::Compare
            } else {
                Precedence::Conditional
            };
            if p.has_leading_comments(self.test.node_id()) {
                p.print_parenthesized_expression(&self.test, ctx & Context::FORBID_IN);
            } else {
                self.test.print_expr(p, test_precedence, ctx & Context::FORBID_IN);
                p.print_inline_trailing_comments(self.test.node_id());
            }
            p.print_soft_space_after_comments();
            p.print_ascii_byte(b'?');
            p.print_expression_comments(&self.consequent, true);
            self.consequent.print_expr(p, Precedence::Yield, Context::empty());
            p.print_inline_trailing_comments(self.consequent.node_id());
            p.print_dangling_comments_after_token(self.node_id());
            p.print_soft_space_after_comments();
            p.print_colon();
            p.print_soft_space();
            if p.has_trailing_comments(self.alternate.node_id()) {
                p.print_parenthesized_expression(&self.alternate, ctx & Context::FORBID_IN);
            } else {
                p.print_leading_comments_before_expression(&self.alternate);
                // In `a ? b ? async(x) : y => z : w`, TypeScript can read `: y` as
                // an arrow return type. The same ambiguity arises after `(x, y)`.
                // The normal printer already keeps parentheses around the parameter.
                let wrap_arrow = p.options.minify
                    && p.source_type.is_typescript()
                    && matches!(
                        self.alternate.without_parentheses(),
                        Expression::ArrowFunctionExpression(arrow) if !arrow.r#async
                    )
                    && match self.consequent.without_parentheses() {
                        Expression::SequenceExpression(_) => true,
                        Expression::CallExpression(call) => call
                            .callee
                            .get_identifier_reference()
                            .is_some_and(|id| p.get_identifier_reference_name(id) == "async"),
                        _ => false,
                    };
                let precedence = if wrap_arrow { Precedence::Assign } else { Precedence::Yield };
                self.alternate.print_expr(p, precedence, ctx & Context::FORBID_IN);
            }
        });
    }
}

impl GenExpr for AssignmentExpression<'_> {
    fn gen_expr(&self, p: &mut Codegen, precedence: Precedence, ctx: Context) {
        let n = p.code_len();
        let wrap_destructuring = (p.start_of_stmt == n || p.start_of_arrow_expr == n)
            && matches!(self.left, AssignmentTarget::ObjectAssignmentTarget(_));
        let wrap = wrap_destructuring || precedence >= self.precedence();
        p.wrap(wrap, |p| {
            p.add_source_mapping(self.span);
            let left_id = self.left.node_id();
            let target =
                self.left.as_simple_assignment_target().filter(|_| p.has_leading_comments(left_id));
            p.wrap(target.is_some(), |p| {
                p.print_inline_leading_comments(left_id);
                if !cjs_module_lexer::try_print_exports_assignment_target(p, self, ctx) {
                    if let Some(target) = target {
                        target.print_expr(p, Precedence::Lowest, ctx);
                    } else {
                        self.left.print(p, ctx);
                    }
                }
                p.print_inline_trailing_comments(left_id);
            });
            // `a! = b`: keep a separator so the non-null `!` doesn't glue to `=` as `!=`.
            if p.options.minify
                && self.operator == AssignmentOperator::Assign
                && p.prev_op == Some(Operator::Unary(UnaryOperator::LogicalNot))
                && p.prev_op_end == p.code_len()
            {
                p.print_hard_space();
            }
            p.print_soft_space_after_comments();
            p.print_str(self.operator.as_str());
            p.print_soft_space();
            if !p.try_print_parenthesized_value(&self.right, ctx) {
                p.print_leading_comments_before_expression(&self.right);
                self.right.print_expr(p, Precedence::Comma, ctx);
            }
            if wrap {
                p.print_inline_trailing_comments(self.node_id());
            }
        });
    }
}

impl Gen for AssignmentTarget<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        match self {
            match_simple_assignment_target!(Self) => {
                let precedence = match self {
                    Self::TSAsExpression(_) | Self::TSSatisfiesExpression(_) => Precedence::Compare,
                    Self::TSTypeAssertion(_) => Precedence::Prefix,
                    _ => Precedence::Comma,
                };
                self.to_simple_assignment_target().print_expr(p, precedence, Context::empty());
            }
            match_assignment_target_pattern!(Self) => {
                self.to_assignment_target_pattern().print(p, ctx);
            }
        }
    }
}

impl GenExpr for SimpleAssignmentTarget<'_> {
    fn gen_expr(&self, p: &mut Codegen, precedence: Precedence, ctx: Context) {
        match self {
            Self::AssignmentTargetIdentifier(ident) => ident.print(p, ctx),
            Self::ComputedMemberExpression(expr) => expr.print_expr(p, precedence, ctx),
            Self::StaticMemberExpression(expr) => expr.print_expr(p, precedence, ctx),
            Self::PrivateFieldExpression(expr) => expr.print_expr(p, precedence, ctx),
            Self::TSAsExpression(e) => e.print_expr(p, precedence, ctx),
            Self::TSSatisfiesExpression(e) => e.print_expr(p, precedence, ctx),
            Self::TSNonNullExpression(e) => e.print_expr(p, precedence, ctx),
            Self::TSTypeAssertion(e) => e.print_expr(p, precedence, ctx),
        }
    }
}

impl Gen for AssignmentTargetPattern<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        match self {
            Self::ArrayAssignmentTarget(target) => target.print(p, ctx),
            Self::ObjectAssignmentTarget(target) => target.print(p, ctx),
        }
        p.print_inline_trailing_comments(self.node_id());
    }
}

impl Gen for ArrayAssignmentTargetElement<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        match self {
            Self::Elision(hole) => p.print_inline_leading_comments(hole.node_id()),
            _ => self.to_assignment_target_maybe_default().print(p, ctx),
        }
    }
}

impl Gen for ArrayAssignmentTarget<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.add_source_mapping(self.span);
        p.print_array_pattern(
            self.node_id(),
            &self.elements,
            self.rest.as_deref(),
            ArrayAssignmentTargetElement::is_elision,
            ctx,
        );
    }
}

impl Gen for ObjectAssignmentTarget<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.add_source_mapping(self.span);
        if self.properties.is_empty() && self.rest.is_none() {
            p.print_empty_braces_with_comments(self.node_id());
            return;
        }
        p.print_ascii_byte(b'{');
        p.print_list(&self.properties, ctx);
        if let Some(target) = &self.rest {
            if !self.properties.is_empty() {
                p.print_comma_and_soft_space();
            }
            target.print(p, ctx);
        }
        p.print_dangling_comments_after_token(self.node_id());
        p.print_ascii_byte(b'}');
    }
}

impl Gen for AssignmentTargetMaybeDefault<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_inline_leading_comments(self.node_id());
        match self {
            match_assignment_target!(Self) => self.to_assignment_target().print(p, ctx),
            Self::AssignmentTargetWithDefault(target) => target.print(p, ctx),
        }
        p.print_inline_trailing_comments(self.node_id());
    }
}

impl Gen for AssignmentTargetWithDefault<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        self.binding.print(p, ctx);
        p.print_inline_trailing_comments(self.binding.node_id());
        p.print_initializer(&self.init, Context::empty());
    }
}

impl Gen for AssignmentTargetProperty<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_inline_leading_comments(self.node_id());
        match self {
            Self::AssignmentTargetPropertyIdentifier(ident) => ident.print(p, ctx),
            Self::AssignmentTargetPropertyProperty(prop) => prop.print(p, ctx),
        }
        p.print_inline_trailing_comments(self.node_id());
    }
}

impl Gen for AssignmentTargetPropertyIdentifier<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        let ident_name = p.get_identifier_reference_name(&self.binding);
        if ident_name == self.binding.name.as_str() {
            self.binding.print(p, ctx);
        } else {
            // `({x: a} = y);`
            p.print_name(self.binding.name.as_str());
            p.print_colon();
            p.print_soft_space();
            p.print_name(ident_name);
        }
        p.print_inline_trailing_comments(self.binding.node_id());
        if let Some(expr) = &self.init {
            p.print_initializer(expr, Context::empty());
        }
    }
}

impl Gen for AssignmentTargetPropertyProperty<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        let omit_key = if p.options.minify {
            let key_name = match &self.name {
                PropertyKey::StaticIdentifier(ident) => Some(&ident.name),
                _ => None,
            };
            let value_name =
                self.binding.identifier().map(|id| p.get_identifier_reference_name(id));
            match (key_name, value_name) {
                (Some(key_name), Some(value_name)) => key_name == value_name,
                _ => false,
            }
        } else {
            false
        };
        if !omit_key || p.has_comments_between(self.name.node_id(), self.binding.node_id()) {
            p.print_pattern_key(self.node_id(), &self.name, ctx);
        }
        self.binding.print(p, ctx);
    }
}

impl Gen for AssignmentTargetRest<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_inline_leading_comments(self.node_id());
        p.add_source_mapping(self.span);
        p.print_ellipsis();
        p.print_with_inline_comments(&self.target, ctx);
        p.print_inline_trailing_comments(self.node_id());
    }
}

impl GenExpr for SequenceExpression<'_> {
    fn gen_expr(&self, p: &mut Codegen, precedence: Precedence, ctx: Context) {
        let wrap = precedence >= self.precedence();
        p.wrap(wrap, |p| {
            let ctx = ctx.and_forbid_call(false);
            let ctx = if wrap { ctx - Context::FORBID_IN } else { ctx };
            let last_closing_angle = last_closing_angle(p, self.expressions.iter().map(Some));
            for (index, item) in self.expressions.iter().enumerate() {
                if index < last_closing_angle && has_angle(p, item, false) {
                    p.print_parenthesized_expression(item, ctx - Context::FORBID_IN);
                } else if index == 0 && p.has_leading_comments(item.node_id()) {
                    p.print_parenthesized_expression(item, ctx);
                } else {
                    item.print_expr(p, Precedence::Lowest, ctx);
                }
                let Some(next) = self.expressions.get(index + 1) else {
                    p.print_inline_trailing_comments(item.node_id());
                    break;
                };
                let mut trailing = p.take_comments(item.node_id(), Slot::Trailing);
                if index + 2 == self.expressions.len()
                    && let Some(dangling) = p.take_comments(self.node_id(), Slot::Dangling)
                {
                    trailing.get_or_insert_default().extend(dangling);
                }
                if let Some(comments) = &trailing
                    && comments.last().is_some_and(Comment::is_line)
                {
                    p.print_comma();
                    p.print_after_token(comments);
                    p.print_leading_comments_before_expression(next);
                } else {
                    if let Some(comments) = trailing {
                        p.print_after_token(&comments);
                    }
                    p.print_comma();
                    p.print_expression_comments(next, true);
                }
            }
            if wrap {
                p.print_inline_trailing_comments(self.node_id());
            }
        });
    }
}

/// In TypeScript, `a < b, c > /d/` reads as `a<b, c> /d/`. Returns the index of the last item of a
/// comma-separated list with a `>` which could close such type arguments, or 0 if there is none.
/// Only items before it which leave a `<` open need parentheses.
pub fn last_closing_angle<'a: 'b, 'b>(
    p: &Codegen,
    items: impl DoubleEndedIterator<Item = Option<&'b Expression<'a>>> + ExactSizeIterator,
) -> usize {
    if !p.source_type.is_typescript() {
        return 0;
    }
    // A `>` in the first item closes nothing.
    items
        .skip(1)
        .rposition(|item| item.is_some_and(|item| has_angle(p, item, true)))
        .map_or(0, |index| index + 1)
}

/// Prints a list item in parentheses, after any `...`, if it leaves a `<` open.
/// Returns whether it did. `spread` is the span of the `...` element holding the item.
pub fn try_print_closed_item(p: &mut Codegen, item: &Expression<'_>, spread: Option<Span>) -> bool {
    let is_open = has_angle(p, item, false);
    if is_open {
        if let Some(span) = spread {
            p.add_source_mapping(span);
            p.print_ellipsis();
        }
        p.print_parenthesized_expression(item, Context::empty());
    }
    is_open
}

/// The expression of an array element, looking through `...`.
fn element_value<'a, 'b>(element: &'b ArrayExpressionElement<'a>) -> Option<&'b Expression<'a>> {
    match element {
        ArrayExpressionElement::SpreadElement(spread) => Some(&spread.argument),
        _ => element.as_expression(),
    }
}

/// Returns `true` if `expr` prints with an unparenthesized `<` which TypeScript could read as
/// opening type arguments, or with `closing`, with a `>` which could close them.
/// Type syntax has to run unbroken between the two, so a `<` only counts after the last operator
/// which is not type syntax, and a `>` only before the first.
/// It errs towards `true`, which only costs a pair of parentheses.
pub fn has_angle(p: &Codegen, mut expr: &Expression<'_>, closing: bool) -> bool {
    let mut stack: smallvec::SmallVec<[&Expression<'_>; 8]> = smallvec::SmallVec::new();
    loop {
        expr = match expr {
            // Source parentheses which hold comments are printed, so they end the search.
            Expression::ParenthesizedExpression(e)
                if !p.has_leading_or_trailing_comments(e.expression.node_id()) =>
            {
                &e.expression
            }
            Expression::BinaryExpression(e) if closing => {
                if closes_type_arguments(p, e) {
                    return true;
                }
                stack.push(&e.left);
                &e.right
            }
            Expression::BinaryExpression(e) => match e.operator {
                BinaryOperator::LessThan => return true,
                // `>` closes an inner list, and `|` and `&` join types.
                BinaryOperator::GreaterThan => &e.left,
                BinaryOperator::BitwiseOR | BinaryOperator::BitwiseAnd => {
                    stack.push(&e.left);
                    &e.right
                }
                // Looser operators than `<` print it bare on their right.
                operator if operator.precedence() < Precedence::Compare => &e.right,
                // The rest parenthesize a `<` operand, or are not type syntax.
                _ => {
                    let Some(next) = stack.pop() else { return false };
                    next
                }
            },
            Expression::LogicalExpression(e) => {
                if closing {
                    &e.left
                } else {
                    &e.right
                }
            }
            Expression::ConditionalExpression(e) => {
                if closing {
                    &e.test
                } else {
                    &e.alternate
                }
            }
            Expression::AssignmentExpression(e) if !closing => &e.right,
            Expression::YieldExpression(e) if !closing => {
                if let Some(argument) = &e.argument {
                    argument
                } else {
                    let Some(next) = stack.pop() else { return false };
                    next
                }
            }
            // `(x) => c` reads as a function type. `pife` arrows print inside parentheses.
            Expression::ArrowFunctionExpression(e) if !e.pife => {
                if let Some(body) = e.body.as_expression() {
                    body
                } else {
                    let Some(next) = stack.pop() else { return false };
                    next
                }
            }
            Expression::SequenceExpression(e) => {
                if let Some((first, rest)) = e.expressions.split_first() {
                    stack.extend(rest.iter().rev());
                    first
                } else {
                    let Some(next) = stack.pop() else { return false };
                    next
                }
            }
            _ => {
                let Some(next) = stack.pop() else { return false };
                next
            }
        };
    }
}

/// Whether `e` is a `>`, `>>` or `>>>` which TypeScript can read as the end of type arguments,
/// which it only does before a regular expression, a template, `(` or a new line.
pub fn closes_type_arguments(p: &Codegen, e: &BinaryExpression<'_>) -> bool {
    // The lowest precedence an operand needs to print here without parentheses.
    let mut min = match e.operator {
        BinaryOperator::GreaterThan => Precedence::Shift,
        BinaryOperator::ShiftRight | BinaryOperator::ShiftRightZeroFill => Precedence::Add,
        _ => return false,
    };
    if p.has_dangling_comments(e.node_id()) {
        return true;
    }
    // Look for what the right operand starts with.
    let mut expr = &e.right;
    loop {
        // Comments can end the line, or keep source parentheses.
        if p.has_leading_or_trailing_comments(expr.node_id()) {
            return true;
        }
        expr = match expr {
            Expression::ParenthesizedExpression(e) => &e.expression,
            Expression::BinaryExpression(e)
                if e.operator.precedence() >= min && e.operator != BinaryOperator::Exponential =>
            {
                min = e.operator.precedence();
                &e.left
            }
            match_member_expression!(Expression) => {
                min = Precedence::Member;
                expr.to_member_expression().object()
            }
            Expression::CallExpression(e) => {
                min = Precedence::Member;
                &e.callee
            }
            // As a member object or callee, a unary operation is parenthesized.
            Expression::UnaryExpression(_) => return min == Precedence::Member,
            // `a < b > as` does not parse, unlike with other names.
            Expression::Identifier(ident) => {
                return matches!(ident.name.as_str(), "as" | "satisfies");
            }
            // Minifying can print a string as a template.
            Expression::StringLiteral(_) => return p.options.minify,
            Expression::BooleanLiteral(_)
            | Expression::NullLiteral(_)
            | Expression::NumericLiteral(_)
            | Expression::BigIntLiteral(_)
            | Expression::ThisExpression(_)
            | Expression::NewExpression(_)
            | Expression::ArrayExpression(_)
            | Expression::ObjectExpression(_) => return false,
            _ => return true,
        };
    }
}

impl GenExpr for ImportExpression<'_> {
    fn gen_expr(&self, p: &mut Codegen, precedence: Precedence, ctx: Context) {
        let wrap = precedence >= Precedence::New || ctx.intersects(Context::FORBID_CALL);

        let dangling = p.take_comments(self.node_id(), Slot::Dangling);
        let has_comment = dangling.is_some()
            || (!p.comments.is_empty()
                && (p.has_leading_or_trailing_comments(self.source.node_id())
                    || self.options.as_ref().is_some_and(|options| {
                        p.has_leading_or_trailing_comments(options.node_id())
                    })));

        p.wrap(wrap, |p| {
            p.print_space_before_identifier();
            p.add_source_mapping(self.span);
            p.print_str("import");
            if let Some(phase) = self.phase {
                p.print_ascii_byte(b'.');
                p.print_str(phase.as_str());
            }
            p.print_ascii_byte(b'(');
            if has_comment {
                p.indent();
                p.print_argument_start(self.source.node_id());
            }
            let items = [Some(&self.source), self.options.as_ref()];
            if !(last_closing_angle(p, items.into_iter()) > 0
                && try_print_closed_item(p, &self.source, None))
            {
                self.source.print_expr(p, Precedence::Comma, Context::empty());
            }
            if let Some(options) = &self.options {
                p.print_comma();
                if has_comment {
                    p.print_trailing_comments(self.source.node_id());
                    p.print_argument_start(options.node_id());
                } else {
                    p.print_soft_space();
                }
                options.gen_expr(p, Precedence::Comma, Context::empty());
                if has_comment {
                    p.print_trailing_comments(options.node_id());
                }
            } else if has_comment {
                p.print_trailing_comments(self.source.node_id());
            }
            if has_comment {
                if let Some(comments) = dangling {
                    p.print_standalone_comments(&comments);
                } else if p.last_byte() != Some(b'\n') {
                    p.print_soft_newline();
                }
                p.dedent();
            }
            p.print_ascii_byte(b')');
        });
    }
}

impl Gen for TemplateLiteral<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        if self.is_no_substitution_template() {
            p.print_property_key_annotation(self.node_id());
        }
        p.add_source_mapping(self.span);
        p.print_ascii_byte(b'`');
        debug_assert_eq!(self.quasis.len(), self.expressions.len() + 1);
        let (first_quasi, remaining_quasis) = self.quasis.split_first().unwrap();
        let tagged = ctx.contains(Context::TAGGED_TEMPLATE);
        p.print_template_quasi_raw(first_quasi.value.raw.as_str(), tagged);
        for (expr, quasi) in self.expressions.iter().zip(remaining_quasis) {
            p.print_str("${");
            p.print_leading_comments_before_expression(expr);
            // Nested expressions start with an empty context, so they do not inherit the tag.
            p.print_expression(expr);
            p.print_inline_trailing_comments(expr.node_id());
            p.print_ascii_byte(b'}');
            p.add_source_mapping(quasi.span);
            p.print_template_quasi_raw(quasi.value.raw.as_str(), tagged);
        }
        p.print_ascii_byte(b'`');
    }
}

impl GenExpr for TaggedTemplateExpression<'_> {
    fn gen_expr(&self, p: &mut Codegen, _precedence: Precedence, ctx: Context) {
        p.add_source_mapping(self.span);
        // Propagate `FORBID_CALL` to the tag so a `new` callee like `f()` wraps.
        p.print_member_object(&self.tag, ctx);
        if let Some(type_parameters) = &self.type_arguments {
            type_parameters.print(p, ctx);
        }
        p.print_comments_before_punctuation(self.quasi.node_id());
        self.quasi.print(p, ctx | Context::TAGGED_TEMPLATE);
    }
}

impl Gen for Super {
    fn r#gen(&self, p: &mut Codegen, _ctx: Context) {
        p.print_space_before_identifier();
        p.add_source_mapping(self.span);
        p.print_str("super");
    }
}

impl GenExpr for AwaitExpression<'_> {
    fn gen_expr(&self, p: &mut Codegen, precedence: Precedence, ctx: Context) {
        p.wrap(precedence >= self.precedence(), |p| {
            p.print_space_before_identifier();
            p.add_source_mapping(self.span);
            p.print_str("await");
            p.print_soft_space();
            p.print_unary_operand(&self.argument, ctx);
        });
    }
}

impl GenExpr for ChainExpression<'_> {
    fn gen_expr(&self, p: &mut Codegen, precedence: Precedence, ctx: Context) {
        let wrap = precedence >= Precedence::Postfix || ctx.intersects(Context::FORBID_CALL);
        // Once wrapped, the inner element is in a fresh grouping; don't wrap again.
        let (precedence, ctx) =
            if wrap { (Precedence::Lowest, Context::empty()) } else { (precedence, ctx) };
        p.wrap(wrap, |p| match &self.expression {
            ChainElement::CallExpression(expr) => expr.print_expr(p, precedence, ctx),
            ChainElement::TSNonNullExpression(expr) => expr.print_expr(p, precedence, ctx),
            ChainElement::ComputedMemberExpression(expr) => expr.print_expr(p, precedence, ctx),
            ChainElement::StaticMemberExpression(expr) => expr.print_expr(p, precedence, ctx),
            ChainElement::PrivateFieldExpression(expr) => expr.print_expr(p, precedence, ctx),
        });
    }
}

impl GenExpr for NewExpression<'_> {
    fn gen_expr(&self, p: &mut Codegen, precedence: Precedence, ctx: Context) {
        let mut wrap = precedence >= self.precedence();
        let pure = self.pure && p.options.print_annotation_comment();
        if pure && (precedence >= Precedence::Postfix || p.annotation_breaks_line(self.node_id())) {
            wrap = true;
        }
        p.wrap(wrap, |p| {
            if pure {
                p.print_annotation_comment(self.node_id(), AnnotationKind::Pure, false);
            }
            p.print_space_before_identifier();
            p.add_source_mapping(self.span);
            p.print_str("new");
            if !p.comments.is_empty()
                && matches!(
                    self.callee,
                    Expression::CallExpression(_)
                        | Expression::ChainExpression(_)
                        | Expression::TSAsExpression(_)
                        | Expression::TSSatisfiesExpression(_)
                )
            {
                p.print_soft_space();
                p.print_call_operand(&self.callee, Precedence::New, Context::FORBID_CALL);
            } else {
                p.print_expression_comments(&self.callee, true);
                self.callee.print_expr(p, Precedence::New, Context::FORBID_CALL);
            }
            let trailing = p.has_trailing_comments(self.callee.node_id());
            if trailing {
                p.print_inline_trailing_comments(self.callee.node_id());
            }
            if let Some(type_parameters) = &self.type_arguments {
                type_parameters.print(p, ctx);
            }

            // Without `()`, `<`, `>`, `+`, or `-` after `new C<T>` reparses `<T>` as operators.
            if !p.options.minify
                || !self.arguments.is_empty()
                || self.type_arguments.is_some()
                || precedence >= Precedence::Postfix
                || trailing
                || p.has_dangling_comments(self.node_id())
            {
                p.print_arguments(self.node_id(), self.span, &self.arguments, None, ctx);
            }
        });
    }
}

fn print_postfix_operand(
    expr: &Expression<'_>,
    p: &mut Codegen,
    precedence: Precedence,
    ctx: Context,
) {
    // Keep line breaks inside the operand so the postfix operator stays attached.
    let wrap = (p.has_leading_comments(expr.node_id())
        || p.trailing_comment_breaks_line(expr.node_id()))
        && !crate::comment::is_pife_function(expr);
    p.wrap(wrap, |p| {
        if wrap {
            p.print_inline_leading_comments(expr.node_id());
        }
        expr.print_expr(p, if wrap { Precedence::Lowest } else { precedence }, ctx);
        p.print_inline_trailing_comments(expr.node_id());
    });
}

impl Codegen<'_> {
    fn print_as_or_satisfies(
        &mut self,
        id: NodeId,
        expression: &Expression<'_>,
        keyword: &str,
        ty: &TSType<'_>,
        precedence: Precedence,
        ctx: Context,
    ) {
        self.wrap(precedence >= Precedence::Compare, |p| {
            p.print_inline_leading_comments(id);
            print_postfix_operand(expression, p, Precedence::Exponentiation, ctx);
            p.print_soft_space();
            p.print_space_before_identifier();
            p.print_str(keyword);
            let wrap_type = ends_with_asserts_reference(ty);
            if wrap_type || type_starts_with_non_identifier(ty) {
                p.print_soft_space();
            } else {
                p.print_hard_space();
            }
            p.wrap(wrap_type, |p| ty.print(p, ctx));
            p.print_inline_trailing_comments(id);
        });
    }
}

impl GenExpr for TSAsExpression<'_> {
    fn gen_expr(&self, p: &mut Codegen, precedence: Precedence, ctx: Context) {
        p.print_as_or_satisfies(
            self.node_id(),
            &self.expression,
            "as",
            &self.type_annotation,
            precedence,
            ctx,
        );
    }
}

impl GenExpr for TSSatisfiesExpression<'_> {
    fn gen_expr(&self, p: &mut Codegen, precedence: Precedence, ctx: Context) {
        p.print_as_or_satisfies(
            self.node_id(),
            &self.expression,
            "satisfies",
            &self.type_annotation,
            precedence,
            ctx,
        );
    }
}

impl GenExpr for TSNonNullExpression<'_> {
    fn gen_expr(&self, p: &mut Codegen, _precedence: Precedence, ctx: Context) {
        p.print_inline_leading_comments(self.node_id());
        print_postfix_operand(&self.expression, p, Precedence::Postfix, ctx);
        p.print_ascii_byte(b'!');
        // Remember the `!` so a following `=` doesn't retokenize as `!=`/`!==`.
        p.prev_op = Some(Operator::Unary(UnaryOperator::LogicalNot));
        p.prev_op_end = p.code().len();
        p.print_inline_trailing_comments(self.node_id());
    }
}

impl GenExpr for TSInstantiationExpression<'_> {
    fn gen_expr(&self, p: &mut Codegen, precedence: Precedence, ctx: Context) {
        // Wrap any operand: a following `<`, `>`, `+`, `-`, call, member access, or template
        // would stop `f<T>` from reparsing as an instantiation expression.
        let wrap = precedence > Precedence::Conditional;
        p.wrap(wrap, |p| {
            p.print_inline_leading_comments(self.node_id());
            // Wrap a lower-precedence operand so `(a ?? b)<T>` isn't emitted as `a ?? b<T>`.
            print_postfix_operand(&self.expression, p, Precedence::Postfix, ctx);
            self.type_arguments.print(p, ctx);
            p.print_inline_trailing_comments(self.node_id());
        });
        if p.options.minify && !wrap {
            p.print_hard_space();
        }
    }
}

impl GenExpr for TSTypeAssertion<'_> {
    fn gen_expr(&self, p: &mut Codegen, precedence: Precedence, ctx: Context) {
        p.wrap(precedence >= self.precedence(), |p| {
            p.print_inline_leading_comments(self.node_id());
            // Avoid merging into `<<` when this assertion follows a `<` operator,
            // e.g. minified `a < <T>x` must not become `a<<T>x` (a shift token).
            if p.last_byte() == Some(b'<') {
                p.print_hard_space();
            }
            p.print_ascii_byte(b'<');
            // var r = < <T>(x: T) => T > ((x) => { return null; });
            //          ^ make sure space is printed here.
            if matches!(self.type_annotation, TSType::TSFunctionType(_)) {
                p.print_hard_space();
            }
            self.type_annotation.print(p, ctx);
            p.print_ascii_byte(b'>');
            // The operand is a `UnaryExpression`, so print it like a unary argument
            // (`<T>-x`, not `<T>(-x)`) while still wrapping looser operands.
            if p.has_leading_comments(self.expression.node_id()) {
                p.print_parenthesized_expression(&self.expression, ctx);
            } else {
                self.expression.print_expr(p, Precedence::Exponentiation, ctx);
            }
            p.print_inline_trailing_comments(self.node_id());
        });
    }
}

impl Gen for ImportMeta {
    fn r#gen(&self, p: &mut Codegen, _ctx: Context) {
        p.print_space_before_identifier();
        p.add_source_mapping(self.span);
        p.print_str("import.");
        p.print_dangling_operand_comments(self.node_id());
        p.print_str("meta");
    }
}

impl Gen for NewTarget {
    fn r#gen(&self, p: &mut Codegen, _ctx: Context) {
        p.print_space_before_identifier();
        p.add_source_mapping(self.span);
        p.print_str("new.");
        p.print_dangling_operand_comments(self.node_id());
        p.print_str("target");
    }
}

impl Gen for Class<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        let n = p.code_len();
        let wrap = self.is_expression() && (p.start_of_stmt == n || p.start_of_default_export == n);
        let ctx = ctx.and_forbid_call(false);
        p.wrap(wrap, |p| {
            p.print_inline_leading_comments(self.node_id());
            p.print_decorators(&self.decorators, ctx);
            p.print_space_before_identifier();
            p.add_source_mapping(self.span);
            if self.declare {
                p.print_str("declare ");
            }
            if self.r#abstract {
                p.print_str("abstract ");
            }
            if !self.is_expression() {
                p.print_dangling_comments_before_token(self.node_id());
            }
            p.print_str("class");
            if let Some(id) = &self.id {
                p.print_hard_space();
                p.print_leading_comments_before_token(id.node_id());
                id.print(p, ctx);
                p.print_inline_trailing_comments(id.node_id());
            }
            if let Some(type_parameters) = self.type_parameters.as_ref() {
                type_parameters.print(p, ctx);
            }
            // Moving a line break before a class expression can terminate a return or yield.
            if self.is_expression() {
                p.print_dangling_comments_after_token(self.node_id());
            }
            if let Some(heritage) = &self.heritage {
                p.print_soft_space_after_comments();
                p.print_space_before_identifier();
                p.print_str("extends");
                if p.options.minify {
                    p.print_hard_space();
                }
                p.print_expression_comments(&heritage.expression, true);
                heritage.expression.print_expr(p, Precedence::Postfix, Context::empty());
                p.print_inline_trailing_comments(heritage.expression.node_id());
                if let Some(super_type_parameters) = &heritage.type_arguments {
                    super_type_parameters.print(p, ctx);
                }
            }
            if !self.implements.is_empty() {
                p.print_soft_space_after_comments();
                p.print_space_before_identifier();
                p.print_str("implements ");
                p.print_list(&self.implements, ctx);
            }
            p.print_soft_space_after_comments();
            p.print_leading_comments_before_token(self.body.node_id());
            p.enter_class();
            self.body.print(p, ctx);
            p.needs_semicolon = false;
            p.exit_class();
        });
    }
}

impl Gen for ClassBody<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        let first = self.body.first().map(GetNodeId::node_id);
        p.print_curly_braces(self.span, self.body.is_empty(), first, |p| {
            for (i, item) in self.body.iter().enumerate() {
                p.print_semicolon_if_needed();
                p.print_class_member_comments(item);
                p.print_indent();
                item.gen_statement(p, ctx);
                p.print_statement_trailing_comments(item.node_id());
                p.print_newline_before(self.body.get(i + 1).map(GetNodeId::node_id));
            }
            if self.body.is_empty() {
                p.print_dangling_comments(self.node_id());
            } else if let Some(comments) = p.take_comments(self.node_id(), Slot::Dangling) {
                p.print_semicolon_if_needed();
                p.print_standalone_comments(&comments);
            }
        });
    }
}

impl GenStatement for ClassElement<'_> {
    fn gen_statement(&self, p: &mut Codegen, ctx: Context) {
        match self {
            Self::StaticBlock(elem) => elem.print(p, ctx),
            Self::MethodDefinition(elem) => elem.print(p, ctx),
            Self::PropertyDefinition(elem) => {
                elem.print(p, ctx);
                p.print_semicolon_after_statement();
            }
            Self::AccessorProperty(elem) => {
                elem.print(p, ctx);
                p.print_semicolon_after_statement();
            }
            Self::TSIndexSignature(elem) => {
                elem.print(p, ctx);
                p.print_semicolon_after_statement();
            }
        }
    }
}

impl Gen for JSXIdentifier<'_> {
    fn r#gen(&self, p: &mut Codegen, _ctx: Context) {
        p.add_source_mapping_for_name(self.span, &self.name);
        p.print_str(self.name.as_str());
    }
}

impl Gen for JSXMemberExpressionObject<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        match self {
            Self::IdentifierReference(ident) => p.print_jsx_identifier_reference(ident),
            Self::MemberExpression(member_expr) => member_expr.print(p, ctx),
            Self::ThisExpression(expr) => expr.print(p, ctx),
        }
    }
}

impl Gen for JSXMemberExpression<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        self.object.print(p, ctx);
        p.print_jsx_comments(self.object.node_id(), Slot::Trailing);
        p.print_ascii_byte(b'.');
        p.print_jsx_comments(self.property.node_id(), Slot::Leading);
        self.property.print(p, ctx);
    }
}

impl Gen for JSXElementName<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_jsx_comments(self.node_id(), Slot::Leading);
        match self {
            Self::Identifier(identifier) => identifier.print(p, ctx),
            Self::IdentifierReference(identifier) => p.print_jsx_identifier_reference(identifier),
            Self::NamespacedName(namespaced_name) => namespaced_name.print(p, ctx),
            Self::MemberExpression(member_expr) => member_expr.print(p, ctx),
            Self::ThisExpression(expr) => expr.print(p, ctx),
        }
        p.print_jsx_comments(self.node_id(), Slot::Trailing);
    }
}

impl Gen for JSXNamespacedName<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        self.namespace.print(p, ctx);
        p.print_jsx_comments(self.namespace.node_id(), Slot::Trailing);
        p.print_colon();
        p.print_jsx_comments(self.name.node_id(), Slot::Leading);
        self.name.print(p, ctx);
    }
}

impl Gen for JSXAttributeName<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        match self {
            Self::Identifier(ident) => ident.print(p, ctx),
            Self::NamespacedName(namespaced_name) => namespaced_name.print(p, ctx),
        }
    }
}

impl Gen for JSXAttribute<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        self.name.print(p, ctx);
        if let Some(value) = &self.value {
            p.print_jsx_comments(self.name.node_id(), Slot::Trailing);
            p.print_equal();
            p.print_jsx_comments(value.node_id(), Slot::Leading);
            value.print(p, ctx);
        }
    }
}

impl Gen for JSXEmptyExpression {
    fn r#gen(&self, p: &mut Codegen, _ctx: Context) {
        p.print_dangling_comments(self.node_id());
        // Clear the flag so the comment doesn't leak a space onto the next indent.
        p.print_next_indent_as_space = false;
    }
}

fn print_jsx_expression(
    expr: &(impl Gen + GetNodeId),
    p: &mut Codegen,
    precedence: Precedence,
    ctx: Context,
) {
    // When the parser strips parentheses, keep a trailing comment inside the operand
    // of a postfix operation, including `as` and `satisfies`.
    let wrap = precedence >= Precedence::Exponentiation && p.has_trailing_comments(expr.node_id());
    p.wrap(wrap, |p| {
        // Keep the opening JSX `<` from turning a comparison into a shift.
        if p.prev_op_end == p.code_len()
            && p.prev_op == Some(Operator::Binary(BinaryOperator::LessThan))
        {
            p.print_hard_space();
        }
        expr.print(p, ctx);
        p.print_inline_trailing_comments(expr.node_id());
    });
}

impl Gen for JSXExpression<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        if let Self::EmptyExpression(expr) = self {
            expr.print(p, ctx);
        } else {
            print_jsx_container_expression(self.to_expression(), p);
        }
    }
}

fn print_jsx_container_expression(expr: &Expression<'_>, p: &mut Codegen) {
    if !p.comments.is_empty() && matches!(expr, Expression::SequenceExpression(_)) {
        return p.print_parenthesized_expression(expr, Context::empty());
    }
    p.print_leading_comments_before_expression(expr);
    expr.print_expr(p, Precedence::Comma, Context::empty());
    p.print_jsx_comments(expr.node_id(), Slot::Trailing);
}

impl Gen for JSXExpressionContainer<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_ascii_byte(b'{');
        self.expression.print(p, ctx);
        p.print_dangling_comments(self.node_id());
        p.print_ascii_byte(b'}');
    }
}

impl Gen for JSXAttributeValue<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        match self {
            Self::Fragment(fragment) => fragment.print(p, ctx),
            Self::Element(el) => el.print(p, ctx),
            Self::StringLiteral(lit) => {
                if let Some(value) = lit.value.as_str() {
                    let quote = if value.contains('"') { b'\'' } else { b'"' };
                    p.print_ascii_byte(quote);
                    // Parsed attributes retain their entity spelling. Generated values may contain
                    // both quotes, so escape the delimiter without changing existing entities.
                    let mut parts = value.split(char::from(quote));
                    p.print_str(parts.next().unwrap());
                    for part in parts {
                        p.print_str(if quote == b'\'' { "&apos;" } else { "&quot;" });
                        p.print_str(part);
                    }
                    p.print_ascii_byte(quote);
                } else {
                    // JSX strings have no backslash escapes. A JavaScript string expression
                    // preserves lone surrogates without decoding any literal entity text.
                    p.print_ascii_byte(b'{');
                    p.print_string_literal(lit, false);
                    p.print_ascii_byte(b'}');
                }
            }
            Self::ExpressionContainer(expr_container) => expr_container.print(p, ctx),
        }
    }
}

impl Gen for JSXSpreadAttribute<'_> {
    fn r#gen(&self, p: &mut Codegen, _ctx: Context) {
        p.add_source_mapping(self.span);
        p.print_ascii_byte(b'{');
        if let Some(comments) = p.take_comments(self.node_id(), Slot::Dangling) {
            p.print_inline_comment_group(&comments);
        }
        p.print_ellipsis();
        print_jsx_container_expression(&self.argument, p);
        p.add_source_mapping_end(self.span);
        p.print_ascii_byte(b'}');
    }
}

impl Gen for JSXAttributeItem<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        if !p.comments.is_empty() {
            p.print_inline_leading_comments(self.node_id());
        }
        match self {
            Self::Attribute(attr) => attr.print(p, ctx),
            Self::SpreadAttribute(spread_attr) => spread_attr.print(p, ctx),
        }
        p.print_jsx_comments(self.node_id(), Slot::Trailing);
    }
}

impl Gen for JSXElement<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        // Opening element.
        // Cannot `impl Gen for JSXOpeningElement` because it needs to know value of `self.closing_element`
        // to determine whether to print a trailing `/`.
        p.add_source_mapping(self.opening_element.span);
        p.print_ascii_byte(b'<');
        self.opening_element.name.print(p, ctx);
        if let Some(type_arguments) = &self.opening_element.type_arguments {
            type_arguments.print(p, ctx);
        }
        for attr in &self.opening_element.attributes {
            if p.options.minify && matches!(attr, JSXAttributeItem::Attribute(_)) {
                p.print_hard_space();
            } else {
                p.print_soft_space_after_comments();
            }
            attr.print(p, ctx);
        }
        if self.closing_element.is_none() {
            p.print_soft_space_after_comments();
            p.print_ascii_byte(b'/');
            p.print_jsx_comments(self.opening_element.node_id(), Slot::Dangling);
        }
        p.print_ascii_byte(b'>');

        // Children
        for child in &self.children {
            child.print(p, ctx);
        }

        // Closing element
        if let Some(closing_element) = &self.closing_element {
            p.add_source_mapping(closing_element.span);
            p.print_ascii_byte(b'<');
            p.print_jsx_comments(closing_element.node_id(), Slot::Dangling);
            p.print_ascii_byte(b'/');
            closing_element.name.print(p, ctx);
            p.print_ascii_byte(b'>');
        }
    }
}

impl Gen for JSXOpeningFragment {
    fn r#gen(&self, p: &mut Codegen, _ctx: Context) {
        p.add_source_mapping(self.span);
        p.print_ascii_byte(b'<');
        p.print_jsx_comments(self.node_id(), Slot::Dangling);
        p.print_ascii_byte(b'>');
    }
}

impl Gen for JSXClosingFragment {
    fn r#gen(&self, p: &mut Codegen, _ctx: Context) {
        p.add_source_mapping(self.span);
        p.print_str("</");
        p.print_jsx_comments(self.node_id(), Slot::Dangling);
        p.print_ascii_byte(b'>');
    }
}

impl Gen for JSXText<'_> {
    fn r#gen(&self, p: &mut Codegen, _ctx: Context) {
        p.add_source_mapping(self.span);
        p.print_str(self.value.as_str());
    }
}

impl Gen for JSXSpreadChild<'_> {
    fn r#gen(&self, p: &mut Codegen, _ctx: Context) {
        p.print_ascii_byte(b'{');
        p.print_jsx_comments(self.node_id(), Slot::Dangling);
        p.print_ellipsis();
        print_jsx_container_expression(&self.expression, p);
        p.print_ascii_byte(b'}');
    }
}

impl Gen for JSXChild<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        match self {
            Self::Fragment(fragment) => fragment.print(p, ctx),
            Self::Element(el) => el.print(p, ctx),
            Self::Spread(spread) => spread.print(p, ctx),
            Self::ExpressionContainer(expr_container) => expr_container.print(p, ctx),
            Self::Text(text) => text.print(p, ctx),
        }
    }
}

impl Gen for JSXFragment<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        self.opening_fragment.print(p, ctx);
        for child in &self.children {
            child.print(p, ctx);
        }
        self.closing_fragment.print(p, ctx);
    }
}

impl Gen for StaticBlock<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.add_source_mapping(self.span);
        p.print_str("static");
        p.print_soft_space();
        let first = self.body.first().map(GetNodeId::node_id);
        p.print_braced_body(self.node_id(), self.span, first, |p| {
            p.print_stmts(&self.body, ctx);
        });
        p.needs_semicolon = false;
    }
}

impl Gen for MethodDefinition<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.add_source_mapping(self.span);
        p.print_decorators(&self.decorators, ctx);
        p.print_class_member_modifiers(
            self.accessibility,
            self.r#type.is_abstract(),
            self.r#static,
            self.r#override,
        );
        match &self.kind {
            MethodDefinitionKind::Constructor | MethodDefinitionKind::Method => {}
            MethodDefinitionKind::Get => p.print_class_modifier("get"),
            MethodDefinitionKind::Set => p.print_class_modifier("set"),
        }
        if self.value.r#async {
            p.print_class_modifier("async");
        }
        let comments = p.take_comments(self.node_id(), Slot::Dangling);
        let (before, after) = split_member_comments(&self.key, comments.as_deref());
        p.print_before_token(before);
        if self.value.generator {
            p.print_ascii_byte(b'*');
            if !self.key.is_computed() && p.has_leading_comments(self.key.node_id()) {
                p.print_soft_space_before_comments(self.key.node_id());
            }
        }
        print_member_key(&self.key, self.optional, after, p, ctx);
        p.print_comments_before_punctuation(self.value.node_id());
        p.print_function_signature_and_body(&self.value, ctx);
        if self.value.body.is_none() {
            p.print_semicolon();
        }
    }
}

impl Gen for PropertyDefinition<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.add_source_mapping(self.span);
        p.print_decorators(&self.decorators, ctx);
        if self.declare {
            p.print_class_modifier("declare");
        }
        p.print_class_member_modifiers(
            self.accessibility,
            self.r#type.is_abstract(),
            self.r#static,
            self.r#override,
        );
        if self.readonly {
            p.print_class_modifier("readonly");
        }
        print_signature_key(self.node_id(), &self.key, self.optional, p, ctx);
        p.print_class_field_suffix(
            self.definite,
            self.type_annotation.as_deref(),
            self.value.as_ref(),
            ctx,
        );
    }
}

impl Gen for AccessorProperty<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.add_source_mapping(self.span);
        p.print_decorators(&self.decorators, ctx);
        p.print_class_member_modifiers(
            self.accessibility,
            self.r#type.is_abstract(),
            self.r#static,
            self.r#override,
        );
        p.print_space_before_identifier();
        p.print_str("accessor");
        if self.key.is_computed() || matches!(self.key, PropertyKey::PrivateIdentifier(_)) {
            p.print_soft_space();
        } else {
            p.print_hard_space();
        }
        print_signature_key(self.node_id(), &self.key, false, p, ctx);
        p.print_class_field_suffix(
            self.definite,
            self.type_annotation.as_deref(),
            self.value.as_ref(),
            ctx,
        );
    }
}

impl Gen for PrivateIdentifier<'_> {
    fn r#gen(&self, p: &mut Codegen, _ctx: Context) {
        let mangled = p.private_member_mappings.as_ref().and_then(|mappings| {
            p.current_class_ids()
                .find_map(|class_id| mappings.get(class_id).and_then(|m| m.get(self.name.as_str())))
                .cloned()
        });
        // Name the mapping after what is printed, not after what the AST holds, so a mangled name
        // is recorded as a rename and an unmangled one as no rename at all
        let name = mangled.as_deref().unwrap_or(self.name.as_str());

        p.add_source_mapping_for_private_name(self.span, name);
        p.print_ascii_byte(b'#');
        p.print_name(name);
    }
}

impl Codegen<'_> {
    fn print_class_member_comments(&mut self, item: &ClassElement<'_>) {
        let id = item.node_id();
        if self.has_dangling_comments(id)
            && !matches!(item, ClassElement::StaticBlock(_))
            && let Some(group) = self.comments.get_mut(&(id, Slot::Dangling))
        {
            let before = match item.property_key() {
                Some(key) => split_member_comments(key, Some(group)).0,
                None => group.as_slice(),
            };
            // A line break after `async` or `readonly` can turn the modifier into a field.
            if let Some(last) = before.iter().rposition(|c| c.is_line() || c.is_multiline_block()) {
                let moved = if last + 1 == group.len() {
                    self.take_comments(id, Slot::Dangling).unwrap()
                } else {
                    group.drain(..=last).collect()
                };
                if let Some(leading) = self.take_comments(id, Slot::Leading) {
                    self.print_standalone_comments(&leading);
                }
                self.print_standalone_comments(&moved);
                return;
            }
        }
        self.print_leading_comments(id);
    }

    fn print_class_modifier(&mut self, modifier: &str) {
        self.print_space_before_identifier();
        self.print_str(modifier);
        self.print_soft_space();
    }

    fn print_class_member_modifiers(
        &mut self,
        accessibility: Option<TSAccessibility>,
        is_abstract: bool,
        is_static: bool,
        is_override: bool,
    ) {
        if let Some(accessibility) = accessibility {
            self.print_class_modifier(accessibility.as_str());
        }
        if is_abstract {
            self.print_class_modifier("abstract");
        }
        if is_static {
            self.print_class_modifier("static");
        }
        if is_override {
            self.print_class_modifier("override");
        }
    }

    fn print_class_field_suffix(
        &mut self,
        definite: bool,
        type_annotation: Option<&TSTypeAnnotation<'_>>,
        value: Option<&Expression<'_>>,
        ctx: Context,
    ) {
        if definite {
            self.print_ascii_byte(b'!');
        }
        if let Some(type_annotation) = type_annotation {
            self.print_type_annotation(type_annotation, ctx);
        }
        if let Some(value) = value {
            self.print_initializer(value, Context::empty());
        }
    }

    fn print_initializer(&mut self, value: &Expression<'_>, ctx: Context) {
        self.print_soft_space_after_comments();
        self.print_equal();
        self.print_soft_space();
        self.print_leading_comments_before_expression(value);
        value.print_expr(self, Precedence::Comma, ctx);
        self.print_inline_trailing_comments(value.node_id());
    }

    fn print_array_pattern<T: Gen + GetNodeId>(
        &mut self,
        id: NodeId,
        elements: &[T],
        rest: Option<&impl Gen>,
        is_elision: impl Fn(&T) -> bool,
        ctx: Context,
    ) {
        self.print_ascii_byte(b'[');
        for (index, item) in elements.iter().enumerate() {
            if index != 0 {
                self.print_soft_space_after_comments();
            }
            item.print(self, ctx);
            // A hole owns its comma, including any comment after it.
            if is_elision(item) {
                self.print_comma();
                self.print_inline_trailing_comments(item.node_id());
            } else if index + 1 < elements.len() || rest.is_some() {
                self.print_comma();
            }
        }
        if let Some(rest) = rest {
            if !elements.is_empty() {
                self.print_soft_space_after_comments();
            }
            rest.print(self, ctx);
        }
        if let Some(comments) = self.take_comments(id, Slot::Dangling) {
            self.print_after_token(&comments);
            if elements.is_empty() && rest.is_none() {
                self.print_soft_space_after_comments();
            }
        }
        self.print_ascii_byte(b']');
    }

    fn print_computed_key(&mut self, expr: &Expression<'_>) {
        self.print_ascii_byte(b'[');
        self.print_leading_comments_before_expression(expr);
        expr.print_expr(self, Precedence::Comma, Context::empty());
        self.print_inline_trailing_comments(expr.node_id());
        self.print_ascii_byte(b']');
    }

    fn print_pattern_key(&mut self, id: NodeId, key: &PropertyKey<'_>, ctx: Context) {
        if let Some(expr) = key.as_expression() {
            self.print_computed_key(expr);
            self.print_dangling_comments_after_token(id);
        } else {
            key.print(self, ctx);
            self.print_inline_trailing_comments(key.node_id());
        }
        self.print_colon();
        self.print_soft_space();
    }
}

impl Gen for BindingPattern<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_inline_leading_comments(self.node_id());
        match self {
            BindingPattern::BindingIdentifier(ident) => ident.print(p, ctx),
            BindingPattern::ObjectPattern(pattern) => pattern.print(p, ctx),
            BindingPattern::ArrayPattern(pattern) => pattern.print(p, ctx),
            BindingPattern::AssignmentPattern(pattern) => pattern.print(p, ctx),
        }
        p.print_inline_trailing_comments(self.node_id());
    }
}

impl Gen for ObjectPattern<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.add_source_mapping(self.span);
        if self.is_empty() {
            p.print_empty_braces_with_comments(self.node_id());
            return;
        }
        p.print_ascii_byte(b'{');
        p.print_soft_space();
        p.print_list(&self.properties, ctx);
        if let Some(rest) = &self.rest {
            if !self.properties.is_empty() {
                p.print_comma_and_soft_space();
            }
            rest.print(p, ctx);
        }
        p.print_dangling_comments_after_token(self.node_id());
        p.print_soft_space_after_comments();
        p.print_ascii_byte(b'}');
    }
}

impl Gen for BindingProperty<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_inline_leading_comments(self.node_id());
        let mut shorthand = false;
        if let PropertyKey::StaticIdentifier(key) = &self.key {
            match &self.value {
                BindingPattern::BindingIdentifier(ident)
                    if key.name == p.get_binding_identifier_name(ident) =>
                {
                    shorthand = true;
                }
                BindingPattern::AssignmentPattern(assignment_pattern) => {
                    if let BindingPattern::BindingIdentifier(ident) = &assignment_pattern.left
                        && key.name == p.get_binding_identifier_name(ident)
                    {
                        shorthand = true;
                    }
                }
                _ => {}
            }
        }

        if !shorthand || p.has_comments_between(self.key.node_id(), self.value.node_id()) {
            p.print_pattern_key(self.node_id(), &self.key, ctx);
        }

        self.value.print(p, ctx);
        p.print_inline_trailing_comments(self.node_id());
    }
}

impl Gen for BindingRestElement<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_binding_rest_element(self, self.span, ctx);
    }
}

impl Codegen<'_> {
    fn print_binding_rest_element(
        &mut self,
        rest: &BindingRestElement<'_>,
        span: Span,
        ctx: Context,
    ) {
        self.print_inline_leading_comments(rest.node_id());
        self.add_source_mapping(span);
        self.print_ellipsis();
        rest.argument.print(self, ctx);
        self.print_inline_trailing_comments(rest.node_id());
    }
}

impl Gen for ArrayPatternElement<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        match self {
            Self::Elision(hole) => p.print_inline_leading_comments(hole.node_id()),
            _ => self.to_binding_pattern().print(p, ctx),
        }
    }
}

impl Gen for ArrayPattern<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.add_source_mapping(self.span);
        p.print_array_pattern(
            self.node_id(),
            &self.elements,
            self.rest.as_deref(),
            ArrayPatternElement::is_elision,
            ctx,
        );
    }
}

impl Gen for AssignmentPattern<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        self.left.print(p, ctx);
        p.print_initializer(&self.right, Context::empty());
    }
}

impl Gen for Decorator<'_> {
    fn r#gen(&self, p: &mut Codegen, _ctx: Context) {
        p.print_leading_comments_before_token(self.node_id());
        p.add_source_mapping(self.span);
        p.print_ascii_byte(b'@');
        let wrap = match &self.expression {
            Expression::CallExpression(call) => !call.callee.is_decorator_member_expression(),
            expr => match expr.without_parentheses() {
                Expression::FunctionExpression(f) if f.pife && f.is_expression() => false,
                Expression::ArrowFunctionExpression(a) if a.pife => false,
                _ => !expr.is_decorator_member_expression(),
            },
        };
        p.wrap(wrap, |p| {
            p.print_leading_comments_before_expression(&self.expression);
            self.expression.print_expr(p, Precedence::Lowest, Context::empty());
            p.print_inline_trailing_comments(self.expression.node_id());
        });
        p.print_inline_trailing_comments(self.node_id());
    }
}

impl Gen for TSClassImplements<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_inline_leading_comments(self.node_id());
        self.expression.print(p, ctx);
        if let Some(type_parameters) = self.type_arguments.as_ref() {
            type_parameters.print(p, ctx);
        }
        p.print_inline_trailing_comments(self.node_id());
    }
}

impl Gen for TSTypeParameterDeclaration<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_comments_before_punctuation(self.node_id());
        let dangling = p.take_comments(self.node_id(), Slot::Dangling);
        p.print_ascii_byte(b'<');
        if p.options.minify || (self.params.len() < 2 && dangling.is_none()) {
            p.print_list(&self.params, ctx);
            if let Some(comments) = dangling {
                p.print_after_token(&comments);
            }
            // A single type parameter needs a comma to disambiguate it from a JSX element.
            if p.source_type.is_jsx() && self.params.len() < 2 {
                p.print_comma();
            }
        } else {
            p.print_multiline_type_list(&self.params, dangling.as_deref(), ctx);
        }
        p.print_ascii_byte(b'>');
        p.print_inline_trailing_comments(self.node_id());
    }
}

impl Codegen<'_> {
    fn print_multiline_type_list<T: Gen + GetNodeId>(
        &mut self,
        items: &[T],
        dangling: Option<&[Comment]>,
        ctx: Context,
    ) {
        // A line comment after the comma can be attached to the last item.
        let trailing = dangling
            .and(items.last())
            .and_then(|last| self.take_comments(last.node_id(), Slot::Trailing));
        self.indent();
        self.print_multiline_list(items, ctx);
        if let Some(comments) = dangling {
            self.print_comma();
            if let Some(trailing) = trailing {
                self.print_standalone_comments(&trailing);
            }
            self.print_standalone_comments(comments);
        } else {
            self.print_soft_newline();
        }
        self.dedent();
        self.print_indent();
    }

    fn print_type_annotation(&mut self, annotation: &TSTypeAnnotation<'_>, ctx: Context) {
        self.print_comments_before_punctuation(annotation.node_id());
        self.print_colon();
        self.print_soft_space();
        annotation.print(self, ctx);
    }

    fn print_arrow_return_type(&mut self, annotation: &TSTypeAnnotation<'_>, ctx: Context) {
        self.print_soft_space_before_comments(annotation.node_id());
        self.print_inline_leading_comments(annotation.node_id());
        self.print_str("=>");
        self.print_soft_space();
        annotation.print(self, ctx);
    }

    fn print_ts_members(
        &mut self,
        id: NodeId,
        span: Span,
        members: &[TSSignature<'_>],
        ctx: Context,
    ) {
        self.print_braced_body(id, span, members.first().map(GetNodeId::node_id), |p| {
            for member in members {
                p.print_leading_comments(member.node_id());
                p.print_indent();
                member.print(p, ctx);
                p.print_semicolon();
                p.print_ts_member_end(member.node_id());
            }
        });
    }
}

impl Gen for TSTypeAnnotation<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        let ty = &self.type_annotation;
        if ctx.contains(Context::ARROW_RETURN) && !matches!(ty, TSType::TSTypePredicate(_)) {
            let ctx = ctx - Context::ARROW_RETURN;
            if p.trailing_comment_breaks_line(ty.node_id())
                || p.trailing_comment_breaks_line(self.node_id())
                || p.comments_break_line(ty.node_id(), Slot::Leading)
            {
                // A single `(T) =>` can be parsed as the start of a function type.
                p.print_str("((");
                ty.print(p, ctx);
                p.print_inline_trailing_comments(self.node_id());
                p.print_str("))");
                return;
            }
            ty.print(p, ctx);
        } else {
            ty.print(p, ctx);
        }
        p.print_inline_trailing_comments(self.node_id());
    }
}

impl Gen for TSType<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        if !p.comments.is_empty()
            && !matches!(self, Self::TSUnionType(_) | Self::TSIntersectionType(_))
        {
            p.print_inline_leading_comments(self.node_id());
        }
        let ctx = ctx.with_typescript();
        match self {
            Self::TSFunctionType(ty) => ty.print(p, ctx),
            Self::TSConstructorType(ty) => ty.print(p, ctx),
            Self::TSArrayType(ty) => ty.print(p, ctx),
            Self::TSTupleType(ty) => ty.print(p, ctx),
            Self::TSUnionType(ty) => ty.print(p, ctx),
            Self::TSParenthesizedType(ty) => ty.print(p, ctx),
            Self::TSIntersectionType(ty) => ty.print(p, ctx),
            Self::TSConditionalType(ty) => ty.print(p, ctx),
            Self::TSInferType(ty) => ty.print(p, ctx),
            Self::TSIndexedAccessType(ty) => ty.print(p, ctx),
            Self::TSMappedType(ty) => ty.print(p, ctx),
            Self::TSNamedTupleMember(ty) => ty.print(p, ctx),
            Self::TSLiteralType(ty) => ty.literal.print(p, ctx),
            Self::TSImportType(ty) => ty.print(p, ctx),
            Self::TSAnyKeyword(_) => p.print_str("any"),
            Self::TSBigIntKeyword(_) => p.print_str("bigint"),
            Self::TSBooleanKeyword(_) => p.print_str("boolean"),
            Self::TSIntrinsicKeyword(_) => p.print_str("intrinsic"),
            Self::TSNeverKeyword(_) => p.print_str("never"),
            Self::TSNullKeyword(_) => p.print_str("null"),
            Self::TSNumberKeyword(_) => p.print_str("number"),
            Self::TSObjectKeyword(_) => p.print_str("object"),
            Self::TSStringKeyword(_) => p.print_str("string"),
            Self::TSSymbolKeyword(_) => p.print_str("symbol"),
            Self::TSThisType(_) => p.print_str("this"),
            Self::TSUndefinedKeyword(_) => p.print_str("undefined"),
            Self::TSUnknownKeyword(_) => p.print_str("unknown"),
            Self::TSVoidKeyword(_) => p.print_str("void"),
            Self::TSTemplateLiteralType(ty) => ty.print(p, ctx),
            Self::TSTypeLiteral(ty) => ty.print(p, ctx),
            Self::TSTypeOperatorType(ty) => ty.print(p, ctx),
            Self::TSTypePredicate(ty) => ty.print(p, ctx),
            Self::TSTypeQuery(ty) => ty.print(p, ctx),
            Self::TSTypeReference(ty) => ty.print(p, ctx),
            Self::JSDocNullableType(ty) => ty.print(p, ctx),
            Self::JSDocNonNullableType(ty) => ty.print(p, ctx),
            Self::JSDocUnknownType(_ty) => p.print_str("unknown"),
        }
        p.print_inline_trailing_comments(self.node_id());
    }
}

impl Codegen<'_> {
    fn print_postfix_type_operand(&mut self, ty: &TSType<'_>, ctx: Context) {
        // A line break before `[` or `?` can end the type.
        let wrap = parenthesize_check_type_of_postfix_type(ty)
            || self.trailing_comment_breaks_line(ty.node_id());
        self.wrap(wrap, |p| ty.print(p, ctx));
    }
}

impl Gen for TSArrayType<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_postfix_type_operand(&self.element_type, ctx);
        p.print_ascii_byte(b'[');
        p.print_dangling_comments(self.node_id());
        p.print_ascii_byte(b']');
    }
}

impl Gen for TSTupleType<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_ascii_byte(b'[');
        if self.element_types.is_empty() {
            p.print_dangling_comments(self.node_id());
        } else if p.options.minify {
            p.print_list(&self.element_types, ctx);
            p.print_dangling_comments_after_token(self.node_id());
        } else if let Some(comments) = p.take_comments(self.node_id(), Slot::Dangling) {
            p.print_multiline_type_list(&self.element_types, Some(&comments), ctx);
        } else {
            p.print_list(&self.element_types, ctx);
        }
        p.print_ascii_byte(b']');
    }
}

pub fn parenthesize_check_type_of_union_type(ty: &TSType<'_>) -> bool {
    match ty {
        TSType::TSUnionType(ty) => ty.types.len() > 1,
        TSType::TSFunctionType(_)
        | TSType::TSConstructorType(_)
        | TSType::TSConditionalType(_)
        | TSType::TSInferType(_) => true,
        _ => false,
    }
}

pub fn parenthesize_check_type_of_intersection_type(ty: &TSType<'_>) -> bool {
    match ty {
        TSType::TSIntersectionType(ty) => ty.types.len() > 1,
        _ => parenthesize_check_type_of_union_type(ty),
    }
}

fn parenthesize_check_type_of_postfix_type(ty: &TSType<'_>) -> bool {
    matches!(
        ty,
        TSType::TSUnionType(_)
            | TSType::TSIntersectionType(_)
            | TSType::TSFunctionType(_)
            | TSType::TSConstructorType(_)
            | TSType::TSConditionalType(_)
            | TSType::TSInferType(_)
            | TSType::TSTypeOperatorType(_)
    )
}

impl Codegen<'_> {
    fn print_union_or_intersection(
        &mut self,
        id: NodeId,
        types: &[TSType<'_>],
        operator: u8,
        needs_parens: impl Fn(&TSType<'_>) -> bool,
        ctx: Context,
    ) {
        for (index, ty) in types.iter().enumerate() {
            if index != 0 {
                self.print_soft_space();
                self.print_ascii_byte(operator);
                self.print_soft_space();
            }
            let wrap = needs_parens(ty);
            let slot = if index == 0 { Slot::Leading } else { Slot::Dangling };
            if let Some(comments) = self.take_comments(id, slot) {
                self.print_type_operand_comments(comments, (!wrap).then_some(ty));
            }
            self.wrap(wrap, |p| ty.print(p, ctx));
        }
    }

    #[cold]
    fn print_type_operand_comments(
        &mut self,
        mut comments: CommentList,
        mut operand: Option<&TSType<'_>>,
    ) {
        // Without parentheses, these comments reparse as one group before the first token.
        while let Some(ty) = operand {
            if let Some(leading) = self.take_comments(ty.node_id(), Slot::Leading) {
                comments.extend(leading);
            }
            operand = match ty {
                TSType::TSUnionType(u) => {
                    u.types.first().filter(|t| !parenthesize_check_type_of_union_type(t))
                }
                TSType::TSIntersectionType(i) => {
                    i.types.first().filter(|t| !parenthesize_check_type_of_intersection_type(t))
                }
                _ => None,
            };
        }
        self.print_inline_comment_group(&comments);
    }
}

impl Gen for TSUnionType<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_union_or_intersection(
            self.node_id(),
            &self.types,
            b'|',
            parenthesize_check_type_of_union_type,
            ctx,
        );
    }
}

impl Gen for TSIntersectionType<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_union_or_intersection(
            self.node_id(),
            &self.types,
            b'&',
            parenthesize_check_type_of_intersection_type,
            ctx,
        );
    }
}

impl Gen for TSParenthesizedType<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_ascii_byte(b'(');
        self.type_annotation.print(p, ctx);
        p.print_ascii_byte(b')');
    }
}

/// Whether `ty` prints starting with a non-identifier byte, so a preceding keyword
/// (`as`, `extends`, `keyof`, ...) needs no separating space when minifying.
/// Conservative: only types that unconditionally start with punctuation are listed,
/// so the worst case is keeping an unnecessary space, never dropping a required one.
fn type_starts_with_non_identifier(ty: &TSType) -> bool {
    match ty {
        TSType::TSTupleType(_)
        | TSType::TSTypeLiteral(_)
        | TSType::TSMappedType(_)
        | TSType::TSFunctionType(_)
        | TSType::TSParenthesizedType(_)
        | TSType::TSTemplateLiteralType(_) => true,
        TSType::TSArrayType(arr) => {
            parenthesize_check_type_of_postfix_type(&arr.element_type)
                || type_starts_with_non_identifier(&arr.element_type)
        }
        TSType::TSLiteralType(lit) => {
            matches!(&lit.literal, TSLiteral::TemplateLiteral(_) | TSLiteral::StringLiteral(_))
        }
        TSType::TSUnionType(u) => u.types.first().is_some_and(|first| {
            parenthesize_check_type_of_union_type(first) || type_starts_with_non_identifier(first)
        }),
        TSType::TSIntersectionType(i) => i.types.first().is_some_and(|first| {
            parenthesize_check_type_of_intersection_type(first)
                || type_starts_with_non_identifier(first)
        }),
        _ => false,
    }
}

/// Whether `ty` prints ending in a bare reference to a type named `asserts`.
///
/// TypeScript reads `asserts` followed by an identifier or keyword on the same line as the start
/// of an assertion predicate (`asserts x`), so `(asserts) extends T ? A : B` must keep its
/// parentheses wherever a keyword can follow the type. The type is followed through the nodes
/// that print a child type last, such as `keyof asserts`, `T | asserts`, `() => asserts`,
/// `infer U extends asserts`, and `!asserts`.
/// A child the printer parenthesizes anyway may also count, which only adds redundant parentheses.
fn ends_with_asserts_reference(ty: &TSType) -> bool {
    match ty {
        TSType::TSTypeReference(reference) => {
            reference.type_arguments.is_none()
                && matches!(
                    &reference.type_name,
                    TSTypeName::IdentifierReference(ident) if ident.name == "asserts"
                )
        }
        TSType::TSUnionType(union) => union.types.last().is_some_and(ends_with_asserts_reference),
        TSType::TSIntersectionType(intersection) => {
            intersection.types.last().is_some_and(ends_with_asserts_reference)
        }
        TSType::TSTypeOperatorType(operator) => {
            ends_with_asserts_reference(&operator.type_annotation)
        }
        TSType::TSFunctionType(function) => {
            ends_with_asserts_reference(&function.return_type.type_annotation)
        }
        TSType::TSConstructorType(constructor) => {
            ends_with_asserts_reference(&constructor.return_type.type_annotation)
        }
        TSType::TSConditionalType(conditional) => {
            ends_with_asserts_reference(&conditional.false_type)
        }
        TSType::TSTypePredicate(predicate) => predicate
            .type_annotation
            .as_ref()
            .is_some_and(|annotation| ends_with_asserts_reference(&annotation.type_annotation)),
        TSType::TSInferType(infer) => {
            infer.type_parameter.constraint.as_ref().is_some_and(ends_with_asserts_reference)
        }
        TSType::JSDocNullableType(nullable) => {
            !nullable.postfix && ends_with_asserts_reference(&nullable.type_annotation)
        }
        TSType::JSDocNonNullableType(non_nullable) => {
            !non_nullable.postfix && ends_with_asserts_reference(&non_nullable.type_annotation)
        }
        _ => false,
    }
}

impl Gen for TSConditionalType<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        // A line break before `extends` prevents the parser from recognizing a conditional type.
        p.wrap(
            matches!(
                &self.check_type,
                TSType::TSFunctionType(_)
                    | TSType::TSConstructorType(_)
                    | TSType::TSConditionalType(_)
            ) || ends_with_asserts_reference(&self.check_type)
                || p.trailing_comment_breaks_line(self.check_type.node_id()),
            |p| {
                self.check_type.print(p, ctx);
            },
        );
        p.print_soft_space();
        p.print_space_before_identifier();
        p.print_str("extends");
        let extends_wrapped = matches!(self.extends_type, TSType::TSConditionalType(_));
        if extends_wrapped || type_starts_with_non_identifier(&self.extends_type) {
            p.print_soft_space();
        } else {
            p.print_hard_space();
        }
        p.wrap(extends_wrapped, |p| {
            self.extends_type.print(p, ctx);
        });
        p.print_soft_space();
        // Avoid `??` when the extends type ends with a postfix nullable `?`.
        if p.last_byte() == Some(b'?') {
            p.print_hard_space();
        }
        p.print_ascii_byte(b'?');
        // Avoid `??` when the true branch starts with a prefix nullable `?`.
        if matches!(&self.true_type, TSType::JSDocNullableType(t) if !t.postfix) {
            p.print_hard_space();
        } else {
            p.print_soft_space();
        }
        self.true_type.print(p, ctx);
        p.print_soft_space();
        p.print_ascii_byte(b':');
        p.print_soft_space();
        self.false_type.print(p, ctx);
    }
}

impl Gen for TSInferType<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_str("infer ");
        let type_parameter = &self.type_parameter;
        p.print_inline_leading_comments(type_parameter.node_id());
        type_parameter.name.print(p, ctx);
        p.print_inline_trailing_comments(type_parameter.name.node_id());
        if let Some(constraint) = &type_parameter.constraint {
            p.print_str(" extends");
            // An `infer` constraint is parsed with conditional types disallowed, so
            // `infer U extends (A extends B ? C : D)` must keep its parentheses.
            let wrap = matches!(constraint, TSType::TSConditionalType(_));
            if wrap || type_starts_with_non_identifier(constraint) {
                p.print_soft_space();
            } else {
                p.print_hard_space();
            }
            p.wrap(wrap, |p| constraint.print(p, ctx));
        }
        p.print_inline_trailing_comments(type_parameter.node_id());
    }
}

impl Gen for TSIndexedAccessType<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_postfix_type_operand(&self.object_type, ctx);
        p.print_ascii_byte(b'[');
        self.index_type.print(p, ctx);
        p.print_ascii_byte(b']');
    }
}

impl Gen for TSMappedType<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        // The mapped type owns comments around the brackets and after the final semicolon.
        let comments = p.take_comments(self.node_id(), Slot::Dangling);
        let comments = comments.as_deref().unwrap_or_default();
        let (before_key, rest) =
            comments.split_at(comments.partition_point(|c| c.span.end <= self.key.span.start));
        p.print_ascii_byte(b'{');
        if let Some(readonly) = self.readonly {
            p.print_soft_space();
            p.print_str(match readonly {
                TSMappedTypeModifierOperator::True => "readonly",
                TSMappedTypeModifierOperator::Plus => "+readonly",
                TSMappedTypeModifierOperator::Minus => "-readonly",
            });
        }
        p.print_after_token(before_key);
        p.print_soft_space_after_comments();
        p.print_ascii_byte(b'[');
        p.print_with_inline_comments(&self.key, ctx);
        p.print_str(" in ");
        p.wrap(self.name_type.is_some() && ends_with_asserts_reference(&self.constraint), |p| {
            self.constraint.print(p, ctx);
        });
        if let Some(name_type) = &self.name_type {
            p.print_str(" as ");
            name_type.print(p, ctx);
        }
        p.print_ascii_byte(b']');
        match self.optional {
            Some(TSMappedTypeModifierOperator::True) => p.print_ascii_byte(b'?'),
            Some(TSMappedTypeModifierOperator::Plus) => p.print_str("+?"),
            Some(TSMappedTypeModifierOperator::Minus) => p.print_str("-?"),
            None => {}
        }
        if let Some(type_annotation) = &self.type_annotation {
            let (before_type, after_type) =
                rest.split_at(rest.partition_point(|c| c.span.end <= type_annotation.span().start));
            p.print_after_token(before_type);
            p.print_colon();
            p.print_soft_space();
            type_annotation.print(p, ctx);
            if !after_type.is_empty() {
                p.print_semicolon();
                if after_type[0].preceded_by_newline() {
                    p.print_standalone_comments(after_type);
                    p.print_indent();
                } else {
                    p.print_after_token(after_type);
                }
            }
        } else {
            p.print_after_token(rest);
        }
        p.print_soft_space_after_comments();
        p.print_ascii_byte(b'}');
    }
}

impl Gen for TSQualifiedName<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        self.left.print(p, ctx);
        p.print_ascii_byte(b'.');
        p.print_with_inline_comments(&self.right, ctx);
    }
}

impl Gen for TSTypeOperator<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_str(self.operator.to_str());
        let wrap = matches!(
            &self.type_annotation,
            TSType::TSUnionType(_)
                | TSType::TSIntersectionType(_)
                | TSType::TSFunctionType(_)
                | TSType::TSConstructorType(_)
                | TSType::TSConditionalType(_)
        );
        if wrap || type_starts_with_non_identifier(&self.type_annotation) {
            p.print_soft_space();
        } else {
            p.print_hard_space();
        }
        p.wrap(wrap, |p| {
            self.type_annotation.print(p, ctx);
        });
    }
}

impl Gen for TSTypePredicate<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        if self.asserts {
            p.print_str("asserts ");
        }
        p.print_inline_leading_comments(self.parameter_name.node_id());
        match &self.parameter_name {
            TSTypePredicateName::Identifier(ident) => {
                ident.print(p, ctx);
            }
            TSTypePredicateName::This(_ident) => {
                p.print_str("this");
            }
        }
        p.print_inline_trailing_comments(self.parameter_name.node_id());
        if let Some(type_annotation) = &self.type_annotation {
            p.print_str(" is");
            let id = type_annotation.node_id();
            if p.has_leading_comments(id) {
                p.print_soft_space_before_comments(id);
                p.print_inline_leading_comments(id);
            } else {
                p.print_hard_space();
            }
            type_annotation.print(p, ctx);
        }
    }
}

impl Gen for TSTypeReference<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        self.type_name.print(p, ctx);
        if let Some(type_parameters) = &self.type_arguments {
            type_parameters.print(p, ctx);
        }
    }
}

impl Gen for JSDocNullableType<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        if self.postfix {
            self.type_annotation.print(p, ctx);
            p.print_ascii_byte(b'?');
        } else {
            // Avoid merging into `??` after a preceding `?` (e.g. a conditional type
            // `A extends B ? ?C : D` minified).
            if p.last_byte() == Some(b'?') {
                p.print_hard_space();
            }
            p.print_ascii_byte(b'?');
            self.type_annotation.print(p, ctx);
        }
    }
}

impl Gen for JSDocNonNullableType<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        if self.postfix {
            self.type_annotation.print(p, ctx);
            p.print_ascii_byte(b'!');
        } else {
            p.print_ascii_byte(b'!');
            self.type_annotation.print(p, ctx);
        }
    }
}

impl Gen for TSTemplateLiteralType<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_ascii_byte(b'`');
        for (index, item) in self.quasis.iter().enumerate() {
            if index != 0
                && let Some(types) = self.types.get(index - 1)
            {
                p.print_str("${");
                types.print(p, ctx);
                p.print_ascii_byte(b'}');
            }
            p.print_template_quasi_raw(item.value.raw.as_str(), false);
        }
        p.print_ascii_byte(b'`');
    }
}

impl Gen for TSTypeLiteral<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_ts_members(self.node_id(), self.span, &self.members, ctx);
    }
}

impl Gen for TSTypeName<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_inline_leading_comments(self.node_id());
        match self {
            Self::IdentifierReference(ident) => {
                ident.print(p, ctx);
            }
            Self::QualifiedName(decl) => decl.print(p, ctx),
            Self::ThisExpression(e) => {
                e.print(p, ctx);
            }
        }
        p.print_inline_trailing_comments(self.node_id());
    }
}

impl Gen for TSLiteral<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        match self {
            Self::BooleanLiteral(decl) => decl.print(p, ctx),
            Self::NumericLiteral(decl) => decl.print_expr(p, Precedence::Lowest, ctx),
            Self::BigIntLiteral(decl) => decl.print_expr(p, Precedence::Lowest, ctx),
            Self::StringLiteral(decl) => decl.print(p, ctx),
            Self::TemplateLiteral(decl) => decl.print(p, ctx),
            Self::UnaryExpression(decl) => decl.print_expr(p, Precedence::Comma, ctx),
        }
    }
}

impl Gen for TSTypeParameter<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        if p.has_dangling_comments(self.node_id()) {
            p.print_inline_leading_comments_with(self.node_id(), Slot::Dangling);
        } else {
            p.print_inline_leading_comments(self.node_id());
        }
        if self.r#const {
            p.print_str("const ");
        }
        if self.r#in {
            p.print_str("in ");
        }
        if self.out {
            p.print_str("out ");
        }
        p.print_leading_comments_before_token(self.name.node_id());
        self.name.print(p, ctx);
        p.print_inline_trailing_comments(self.name.node_id());
        if let Some(constraint) = &self.constraint {
            p.print_str(" extends");
            if type_starts_with_non_identifier(constraint) {
                p.print_soft_space();
            } else {
                p.print_hard_space();
            }
            constraint.print(p, ctx);
        }
        if let Some(default) = &self.default {
            p.print_soft_space();
            p.print_ascii_byte(b'=');
            p.print_soft_space();
            default.print(p, ctx);
        }
        p.print_inline_trailing_comments(self.node_id());
    }
}

impl Gen for TSFunctionType<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        if let Some(type_parameters) = &self.type_parameters {
            type_parameters.print(p, ctx);
        }
        p.print_parameters(&self.params, self.this_param.as_deref(), ctx);
        p.print_arrow_return_type(&self.return_type, ctx);
    }
}

impl Gen for TSThisParameter<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_inline_leading_comments(self.node_id());
        p.print_str("this");
        if let Some(type_annotation) = &self.type_annotation {
            p.print_type_annotation(type_annotation, ctx);
        }
        p.print_inline_trailing_comments(self.node_id());
    }
}

impl Gen for TSSignature<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        let (type_parameters, params, this_param, return_type) = match self {
            Self::TSIndexSignature(sig) => return sig.print(p, ctx),
            Self::TSPropertySignature(sig) => return sig.r#gen(p, ctx),
            Self::TSCallSignatureDeclaration(sig) => {
                (&sig.type_parameters, &sig.params, sig.this_param.as_deref(), &sig.return_type)
            }
            Self::TSConstructSignatureDeclaration(sig) => {
                p.print_str("new ");
                (&sig.type_parameters, &sig.params, None, &sig.return_type)
            }
            Self::TSMethodSignature(sig) => {
                match sig.kind {
                    TSMethodSignatureKind::Method => {}
                    TSMethodSignatureKind::Get => p.print_str("get "),
                    TSMethodSignatureKind::Set => p.print_str("set "),
                }
                print_signature_key(sig.node_id(), &sig.key, sig.optional, p, ctx);
                (&sig.type_parameters, &sig.params, sig.this_param.as_deref(), &sig.return_type)
            }
        };
        if let Some(type_parameters) = type_parameters {
            type_parameters.print(p, ctx);
        }
        p.print_parameters(params, this_param, ctx);
        if let Some(return_type) = return_type {
            p.print_type_annotation(return_type, ctx);
        }
    }
}

fn split_member_comments<'a>(
    key: &PropertyKey<'_>,
    comments: Option<&'a [Comment]>,
) -> (&'a [Comment], &'a [Comment]) {
    // The member owns comments between modifiers and after the key or optional marker.
    let comments = comments.unwrap_or_default();
    comments.split_at(comments.partition_point(|c| c.span.end <= key.span().start))
}

fn print_signature_key(
    id: NodeId,
    key: &PropertyKey<'_>,
    optional: bool,
    p: &mut Codegen,
    ctx: Context,
) {
    let comments = p.take_comments(id, Slot::Dangling);
    let (before, after) = split_member_comments(key, comments.as_deref());
    p.print_before_token(before);
    print_member_key(key, optional, after, p, ctx);
}

fn print_member_key(
    key: &PropertyKey<'_>,
    optional: bool,
    after: &[Comment],
    p: &mut Codegen,
    ctx: Context,
) {
    if let Some(expr) = key.as_expression() {
        p.print_computed_key(expr);
        p.print_after_token(after);
    } else {
        p.print_leading_comments_before_token(key.node_id());
        key.print(p, ctx);
        p.print_inline_trailing_comments(key.node_id());
    }
    if optional {
        p.print_ascii_byte(b'?');
    }
    // Computed keys own the gap after `]`, ordinary keys the gap after `?`.
    if !key.is_computed() {
        p.print_after_token(after);
    }
    if !after.is_empty() {
        p.inline_comment_end = p.code_len();
    }
}

impl Gen for TSPropertySignature<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        if self.readonly {
            p.print_str("readonly ");
        }
        print_signature_key(self.node_id(), &self.key, self.optional, p, ctx);
        if let Some(type_annotation) = &self.type_annotation {
            p.print_type_annotation(type_annotation, ctx);
        }
    }
}

impl Gen for TSTypeQuery<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_str("typeof ");
        self.expr_name.print(p, ctx);
        if let Some(type_params) = &self.type_arguments {
            type_params.print(p, ctx);
        }
    }
}

impl Gen for TSTypeQueryExprName<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        match self {
            match_ts_type_name!(Self) => self.to_ts_type_name().print(p, ctx),
            Self::TSImportType(decl) => p.print_with_inline_comments(decl.as_ref(), ctx),
        }
    }
}

impl Gen for TSImportType<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_str("import(");
        p.print_module_string(&self.source);
        if let Some(options) = &self.options {
            p.print_str(", ");
            p.print_inline_leading_comments(options.node_id());
            options.print_expr(p, Precedence::Lowest, ctx);
            p.print_inline_trailing_comments(options.node_id());
        }
        p.print_ascii_byte(b')');
        p.print_dangling_comments_after_token(self.node_id());
        if let Some(qualifier) = &self.qualifier {
            p.print_ascii_byte(b'.');
            qualifier.print(p, ctx);
        }
        if let Some(type_parameters) = &self.type_arguments {
            type_parameters.print(p, ctx);
        }
    }
}

impl Gen for TSImportTypeQualifier<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_inline_leading_comments(self.node_id());
        match self {
            TSImportTypeQualifier::Identifier(ident) => {
                p.print_name(ident.name.as_str());
            }
            TSImportTypeQualifier::QualifiedName(qualified) => {
                qualified.print(p, ctx);
            }
        }
        p.print_inline_trailing_comments(self.node_id());
    }
}

impl Gen for TSImportTypeQualifiedName<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        self.left.print(p, ctx);
        p.print_ascii_byte(b'.');
        p.print_inline_leading_comments(self.right.node_id());
        p.print_name(self.right.name.as_str());
        p.print_inline_trailing_comments(self.right.node_id());
    }
}

impl Gen for TSTypeParameterInstantiation<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_comments_before_punctuation(self.node_id());
        p.print_ascii_byte(b'<');
        p.print_list(&self.params, ctx);
        p.print_ascii_byte(b'>');
        p.print_inline_trailing_comments(self.node_id());
    }
}

impl Gen for TSIndexSignature<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        if self.r#static {
            p.print_str("static ");
        }
        if self.readonly {
            p.print_str("readonly ");
        }
        p.print_dangling_comments_before_token(self.node_id());
        p.print_ascii_byte(b'[');
        p.print_inline_leading_comments(self.parameter.node_id());
        p.print_name(self.parameter.name.as_str());
        p.print_type_annotation(&self.parameter.type_annotation, ctx);
        p.print_inline_trailing_comments(self.parameter.node_id());
        p.print_ascii_byte(b']');
        p.print_type_annotation(&self.type_annotation, ctx);
    }
}

impl Gen for TSTupleElement<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        match self {
            match_ts_type!(TSTupleElement) => self.to_ts_type().print(p, ctx),
            TSTupleElement::TSOptionalType(ts_type) => {
                p.print_inline_leading_comments(ts_type.node_id());
                p.print_postfix_type_operand(&ts_type.type_annotation, ctx);
                p.print_ascii_byte(b'?');
                p.print_inline_trailing_comments(ts_type.node_id());
            }
            TSTupleElement::TSRestType(ts_type) => {
                p.print_inline_leading_comments(ts_type.node_id());
                p.print_str("...");
                ts_type.type_annotation.print(p, ctx);
                p.print_inline_trailing_comments(ts_type.node_id());
            }
        }
    }
}

impl Gen for TSNamedTupleMember<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        self.label.print(p, ctx);
        p.print_inline_trailing_comments(self.label.node_id());
        if self.optional {
            p.print_ascii_byte(b'?');
            p.print_dangling_comments_after_token(self.node_id());
        }
        p.print_colon();
        p.print_soft_space();
        self.element_type.print(p, ctx);
    }
}

impl Gen for TSExternalModuleDeclaration<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        if self.declare {
            p.print_str("declare ");
        }
        p.print_dangling_comments_before_token(self.node_id());
        p.print_str("module");
        p.print_space_before_identifier();
        p.print_module_string(&self.id);

        if let Some(attributes) = &self.attributes {
            p.print_soft_space_after_comments();
            p.print_str("with");
            p.print_leading_comments_after_token(attributes.node_id());
            p.print_soft_space_after_comments();
            print_ts_module_attributes(attributes, p, ctx);
            p.print_inline_trailing_comments(attributes.node_id());
        }

        if let Some(body) = &self.body {
            p.print_soft_space_after_comments();
            body.print(p, ctx);
        } else {
            p.print_semicolon();
        }
        p.needs_semicolon = false;
    }
}

fn print_ts_module_attributes(attributes: &WithClause<'_>, p: &mut Codegen, ctx: Context) {
    let Some(first) = attributes.with_entries.first() else {
        p.print_ascii_byte(b'{');
        if let Some(comments) = p.take_comments(attributes.node_id(), Slot::Dangling) {
            p.indent();
            p.print_standalone_comments(&comments);
            p.dedent();
            p.print_indent();
        }
        p.print_ascii_byte(b'}');
        return;
    };
    // ESTree exposes only the entries. Anchor braces to the first and last entries
    // so native and ESTree codegen produce the same source maps.
    let span = Span::new(first.span.start, attributes.with_entries.last().unwrap().span.end);
    p.print_braced_body(attributes.node_id(), span, Some(first.node_id()), |p| {
        for attribute in &attributes.with_entries {
            p.print_leading_comments(attribute.node_id());
            p.print_indent();
            attribute.key.print(p, ctx);
            p.print_inline_trailing_comments(attribute.key.node_id());
            p.print_colon();
            p.print_leading_comments_after_token(attribute.value.node_id());
            p.print_soft_space_after_comments();
            p.print_string_literal(&attribute.value, false);
            p.print_inline_trailing_comments(attribute.node_id());
            p.print_semicolon();
            p.print_soft_newline();
        }
    });
}

impl Gen for TSNamespaceDeclaration<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        if self.declare {
            p.print_str("declare ");
        }
        p.print_dangling_comments_before_token(self.node_id());
        p.print_str(self.kind.as_str());
        p.print_space_before_identifier();
        p.print_with_inline_comments(&self.id, ctx);

        let mut body = &self.body;
        loop {
            match body {
                TSNamespaceDeclarationBody::TSNamespaceDeclaration(namespace) => {
                    p.print_ascii_byte(b'.');
                    p.print_inline_leading_comments(namespace.node_id());
                    namespace.id.print(p, ctx);
                    p.print_inline_trailing_comments(namespace.id.node_id());
                    body = &namespace.body;
                }
                TSNamespaceDeclarationBody::TSModuleBlock(body) => {
                    p.print_soft_space_after_comments();
                    body.print(p, ctx);
                    break;
                }
            }
        }
        p.needs_semicolon = false;
    }
}

impl Gen for TSGlobalDeclaration<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        if self.declare {
            p.print_str("declare ");
        }
        p.print_dangling_comments_before_token(self.node_id());
        p.print_str("global");
        p.print_soft_space();
        self.body.print(p, ctx);
        p.needs_semicolon = false;
    }
}

impl Gen for TSModuleBlock<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_inline_leading_comments(self.node_id());
        let first = self
            .directives
            .first()
            .map(GetNodeId::node_id)
            .or_else(|| self.body.first().map(GetNodeId::node_id));
        p.print_braced_body(self.node_id(), self.span, first, |p| {
            p.print_directives_and_statements(&self.directives, &self.body, ctx);
        });
        p.needs_semicolon = false;
    }
}

/// At the top of a type alias body, a bare `intrinsic` reference is parsed as the
/// `intrinsic` keyword (e.g. `type T = intrinsic`), whereas `(intrinsic)` is a reference to a
/// type named `intrinsic` (per TypeScript, the two differ). With `preserve_parens: false` the
/// parser drops the `TSParenthesizedType` wrapper, so codegen must re-add parentheses around the
/// whole alias body whenever its leftmost-printed type is a bare `intrinsic` reference. Otherwise
/// the output re-parses as the keyword, or fails to parse before `|`, `&`, `extends`, or `[]`.
///
/// The leftmost type is followed through the wrapper nodes that print a child type first, so e.g.
/// `(intrinsic)[]`, `(intrinsic)["x"]`, `(intrinsic) | T`, `(intrinsic) & T`, and
/// `(intrinsic) extends T ? ...` are all handled.
///
/// See <https://github.com/oxc-project/oxc/issues/22216>.
fn is_leftmost_intrinsic_reference(ty: &TSType) -> bool {
    match ty {
        TSType::TSTypeReference(reference) => {
            reference.type_arguments.is_none()
                && matches!(
                    &reference.type_name,
                    TSTypeName::IdentifierReference(ident) if ident.name == "intrinsic"
                )
        }
        TSType::TSArrayType(array) => is_leftmost_intrinsic_reference(&array.element_type),
        TSType::TSIndexedAccessType(access) => is_leftmost_intrinsic_reference(&access.object_type),
        TSType::TSUnionType(union) => {
            union.types.first().is_some_and(is_leftmost_intrinsic_reference)
        }
        TSType::TSIntersectionType(intersection) => {
            intersection.types.first().is_some_and(is_leftmost_intrinsic_reference)
        }
        TSType::TSConditionalType(conditional) => {
            is_leftmost_intrinsic_reference(&conditional.check_type)
        }
        _ => false,
    }
}

impl Gen for TSTypeAliasDeclaration<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        if self.declare {
            p.print_str("declare ");
        }
        p.print_dangling_comments_before_token(self.node_id());
        p.print_str("type");
        p.print_space_before_identifier();
        p.print_with_inline_comments(&self.id, ctx);
        if let Some(type_parameters) = &self.type_parameters {
            type_parameters.print(p, ctx);
        }
        p.print_soft_space_after_comments();
        p.print_ascii_byte(b'=');
        p.print_soft_space();
        // A leftmost bare `intrinsic` reference in the alias body must keep parentheses,
        // otherwise it re-parses as the `intrinsic` keyword. See `is_leftmost_intrinsic_reference`.
        let needs_parens = is_leftmost_intrinsic_reference(&self.type_annotation);
        p.wrap(needs_parens, |p| {
            self.type_annotation.print(p, ctx);
        });
    }
}

impl Gen for TSInterfaceDeclaration<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_space_before_identifier();
        if self.declare {
            p.print_str("declare ");
        }
        p.print_dangling_comments_before_token(self.node_id());
        p.print_str("interface");
        p.print_hard_space();
        p.print_with_inline_comments(&self.id, ctx);
        if let Some(type_parameters) = &self.type_parameters {
            type_parameters.print(p, ctx);
        }
        if !self.extends.is_empty() {
            p.print_soft_space_after_comments();
            p.print_space_before_identifier();
            p.print_str("extends ");
            p.print_list(&self.extends, ctx);
        }
        p.print_soft_space_after_comments();
        p.print_inline_leading_comments(self.body.node_id());
        p.print_ts_members(self.body.node_id(), self.body.span, &self.body.body, ctx);
    }
}

impl Gen for TSInterfaceHeritage<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_inline_leading_comments(self.node_id());
        self.type_name.print(p, ctx);
        if let Some(type_parameters) = &self.type_arguments {
            type_parameters.print(p, ctx);
        }
        p.print_inline_trailing_comments(self.node_id());
    }
}

impl Gen for TSEnumDeclaration<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_space_before_identifier();
        if self.declare {
            p.print_str("declare ");
        }
        if self.r#const {
            p.print_str("const ");
        }
        p.print_dangling_comments_before_token(self.node_id());
        p.print_str("enum ");
        p.print_with_inline_comments(&self.id, ctx);
        p.print_soft_space_after_comments();
        self.body.print(p, ctx);
    }
}

impl Gen for TSEnumBody<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_inline_leading_comments(self.node_id());
        let keep_comma = p.has_dangling_comments(self.node_id());
        let first = self.members.first().map(GetNodeId::node_id);
        p.print_braced_body(self.node_id(), self.span, first, |p| {
            for (index, member) in self.members.iter().enumerate() {
                p.print_leading_comments(member.node_id());
                p.print_indent();
                member.print(p, ctx);
                if index != self.members.len() - 1 || keep_comma {
                    p.print_comma();
                }
                p.print_ts_member_end(member.node_id());
            }
        });
    }
}

impl Gen for TSEnumMember<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        let computed = self.id.is_computed();
        if let TSEnumMemberName::ComputedTemplateString(decl) = &self.id {
            p.add_source_mapping(decl.quasis.first().unwrap().span);
        }
        if computed {
            p.print_ascii_byte(b'[');
        }
        p.print_inline_leading_comments(self.id.node_id());
        match &self.id {
            TSEnumMemberName::Identifier(decl) => decl.print(p, ctx),
            TSEnumMemberName::String(decl) | TSEnumMemberName::ComputedString(decl) => {
                p.print_string_literal(decl, false);
            }
            TSEnumMemberName::ComputedTemplateString(decl) => {
                let quasi = decl.quasis.first().unwrap();
                p.print_ascii_byte(b'`');
                p.print_template_quasi_raw(quasi.value.raw.as_str(), false);
                p.print_ascii_byte(b'`');
            }
        }
        p.print_inline_trailing_comments(self.id.node_id());
        if computed {
            p.print_ascii_byte(b']');
        }
        p.print_dangling_comments_after_token(self.node_id());
        if let Some(init) = &self.initializer {
            p.print_soft_space_after_comments();
            p.print_equal();
            p.print_soft_space();
            p.print_leading_comments_before_expression(init);
            init.print_expr(p, Precedence::Comma, ctx);
        }
    }
}

impl Gen for TSConstructorType<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        if self.r#abstract {
            p.print_str("abstract ");
            p.print_dangling_comments_before_token(self.node_id());
        }
        p.print_str("new");
        p.print_soft_space();
        if let Some(type_parameters) = &self.type_parameters {
            type_parameters.print(p, ctx);
        }
        p.print_parameters(&self.params, None, ctx);
        p.print_arrow_return_type(&self.return_type, ctx);
    }
}

impl Gen for TSImportEqualsDeclaration<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_str("import ");
        if self.import_kind.is_type() {
            p.print_str("type ");
        }
        p.print_with_inline_comments(&self.id, ctx);
        p.print_soft_space_after_comments();
        p.print_ascii_byte(b'=');
        p.print_soft_space();
        self.module_reference.print(p, ctx);
    }
}

impl Gen for TSModuleReference<'_> {
    fn r#gen(&self, p: &mut Codegen, ctx: Context) {
        p.print_inline_leading_comments(self.node_id());
        match self {
            Self::ExternalModuleReference(decl) => {
                p.print_str("require");
                p.print_dangling_comments_after_token(self.node_id());
                p.print_ascii_byte(b'(');
                p.print_module_string(&decl.expression);
                p.print_ascii_byte(b')');
            }
            Self::IdentifierReference(ident) => ident.print(p, ctx),
            Self::QualifiedName(qualified) => qualified.print(p, ctx),
        }
        p.print_inline_trailing_comments(self.node_id());
    }
}

impl GenExpr for V8IntrinsicExpression<'_> {
    fn gen_expr(&self, p: &mut Codegen, precedence: Precedence, ctx: Context) {
        let is_statement = p.start_of_stmt == p.code_len();
        let is_export_default = p.start_of_default_export == p.code_len();
        let mut wrap = precedence >= Precedence::New || ctx.intersects(Context::FORBID_CALL);
        if precedence >= Precedence::Postfix {
            wrap = true;
        }

        p.wrap(wrap, |p| {
            if is_export_default {
                p.start_of_default_export = p.code_len();
            } else if is_statement {
                p.start_of_stmt = p.code_len();
            }
            p.add_source_mapping(self.span);
            p.print_ascii_byte(b'%');
            self.name.print(p, Context::empty());
            p.print_arguments(self.node_id(), self.span, &self.arguments, None, ctx);
        });
    }
}
