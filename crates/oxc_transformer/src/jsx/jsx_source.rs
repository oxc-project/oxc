//! React JSX Source
//!
//! This plugin adds `__source` attribute to JSX elements.
//!
//! > This plugin is included in `preset-react`.
//!
//! ## Example
//!
//! Input:
//! ```js
//! <div>foo</div>;
//! <Bar>foo</Bar>;
//! <>foo</>;
//! ```
//!
//! Output:
//! ```js
//! var _jsxFileName = "<CWD>/test.js";
//! <div __source={
//!     { fileName: _jsxFileName, lineNumber: 1, columnNumber: 1 }
//! }>foo</div>;
//! <Bar __source={
//!     { fileName: _jsxFileName, lineNumber: 2, columnNumber: 1 }
//! }>foo</Bar>;
//! <>foo</>;
//! ```
//!
//! ## Implementation
//!
//! Implementation based on [@babel/plugin-transform-react-jsx-source](https://babeljs.io/docs/babel-plugin-transform-react-jsx-source).
//!
//! ## References:
//!
//! * Babel plugin implementation: <https://github.com/babel/babel/blob/v7.26.2/packages/babel-plugin-transform-react-jsx-source/src/index.ts>

use oxc_ast::ast::*;
use oxc_span::{SPAN, Span};
use oxc_syntax::{
    line_terminator::{LS_LAST_2_BYTES, LS_OR_PS_FIRST_BYTE, PS_LAST_2_BYTES},
    symbol::SymbolFlags,
};
use oxc_traverse::{BoundIdentifier, Traverse};

use crate::{context::TraverseCtx, state::TransformState};

const SOURCE: &str = "__source";
const FILE_NAME_VAR: &str = "jsxFileName";

#[derive(Clone, Copy, Default)]
struct LinePosition {
    line: u32,
    start: usize,
}

impl LinePosition {
    #[expect(clippy::cast_possible_truncation)]
    fn advance(mut self, bytes: &[u8], from: usize, to: usize) -> Self {
        let range = &bytes[from..to];
        self.line += memchr::memchr_iter(b'\n', range).count() as u32;
        if let Some(index) = memchr::memrchr(b'\n', range) {
            self.start = from + index + 1;
        }
        for relative in memchr::memchr2_iter(b'\r', LS_OR_PS_FIRST_BYTE, range) {
            let index = from + relative;
            let next = match bytes[index] {
                b'\r' if bytes.get(index + 1) == Some(&b'\n') => continue,
                b'\r' => index + 1,
                _ if matches!(
                    [bytes[index + 1], bytes[index + 2]],
                    LS_LAST_2_BYTES | PS_LAST_2_BYTES
                ) =>
                {
                    index + 3
                }
                _ => continue,
            };
            self.start = self.start.max(next);
            self.line += 1;
        }
        self
    }
}

pub struct JsxSource<'a> {
    filename_var: Option<BoundIdentifier<'a>>,
    checkpoints: Vec<LinePosition>,
}

impl JsxSource<'_> {
    pub fn new() -> Self {
        Self { filename_var: None, checkpoints: Vec::new() }
    }
}

impl<'a> Traverse<'a, TransformState<'a>> for JsxSource<'a> {
    fn exit_program(&mut self, _program: &mut Program<'a>, ctx: &mut TraverseCtx<'a>) {
        if let Some(stmt) = self.get_filename_var_statement(ctx) {
            ctx.state.top_level_statements.insert_statement(stmt);
        }
    }

    fn enter_jsx_opening_element(
        &mut self,
        elem: &mut JSXOpeningElement<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        self.add_source_attribute(elem, ctx);
    }
}

impl<'a> JsxSource<'a> {
    /// Get line and column from offset and source text.
    ///
    /// Line number starts at 1.
    /// Column number is in UTF-16 characters, and starts at 1.
    ///
    /// This matches Babel's output.
    #[expect(clippy::cast_possible_truncation)]
    pub fn get_line_column(&mut self, offset: u32, ctx: &TraverseCtx<'a>) -> (u32, u32) {
        const STRIDE: usize = 1024;
        let source_text = ctx.state.source_text;
        let offset = offset as usize;
        let bytes = source_text.as_bytes();
        let end = if offset == bytes.len() {
            source_text.floor_char_boundary(offset.saturating_sub(1))
        } else {
            offset
        };
        let block = end / STRIDE;
        while self.checkpoints.len() < block {
            let from = self.checkpoints.len() * STRIDE;
            let last = self.checkpoints.last().copied().unwrap_or_default();
            self.checkpoints.push(last.advance(bytes, from, from + STRIDE));
        }
        let checkpoint =
            if block == 0 { LinePosition::default() } else { self.checkpoints[block - 1] };
        let position = checkpoint.advance(bytes, block * STRIDE, end);
        let column = source_text[position.start..offset].encode_utf16().count();
        (position.line + 1, column as u32 + 1)
    }

    pub fn get_object_property_kind_for_jsx_plugin(
        &mut self,
        line: u32,
        column: u32,
        span: Span,
        ctx: &mut TraverseCtx<'a>,
    ) -> ObjectPropertyKind<'a> {
        let key = PropertyKey::new_static_identifier(SPAN, SOURCE, ctx);
        let value = self.get_source_object(line, column, span, ctx);
        ObjectPropertyKind::new_object_property(SPAN, key, value, false, ctx)
    }

    /// `<sometag __source={ { fileName: 'this/file.js', lineNumber: 10, columnNumber: 1 } } />`
    ///           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    fn add_source_attribute(
        &mut self,
        elem: &mut JSXOpeningElement<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        // Don't add `__source` if this node was generated
        if elem.span.is_unspanned() {
            return;
        }

        // Don't add `__source` if it already exists
        if elem.attributes.iter().any(|item| {
            matches!(item, JSXAttributeItem::Attribute(attribute)
                if matches!(&attribute.name, JSXAttributeName::Identifier(ident) if ident.name == SOURCE))
        }) {
            return;
        }

        let key = JSXAttributeName::new_identifier(SPAN, SOURCE, ctx);
        let (line, column) = self.get_line_column(elem.span.start, ctx);
        let object = self.get_source_object(line, column, elem.span, ctx);
        let value =
            JSXAttributeValue::new_expression_container(SPAN, JSXExpression::from(object), ctx);
        let attribute_item = JSXAttributeItem::new_attribute(SPAN, key, Some(value), ctx);
        elem.attributes.push(attribute_item);
    }

    /// Build the debug object `{ fileName, lineNumber, columnNumber }` of a dev-mode `jsxDEV`
    /// call, or the value of an `__source` attribute.
    ///
    /// `span` is the span of the element the object describes, and is given to the object and the
    /// recorded line and column numbers, so the lines they print on map to the element instead of
    /// being attributed to whatever is printed before them.
    #[expect(clippy::cast_lossless)]
    pub fn get_source_object(
        &mut self,
        line: u32,
        column: u32,
        span: Span,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let filename = {
            let key = PropertyKey::new_static_identifier(SPAN, "fileName", ctx);
            let value = self.get_filename_var(ctx).create_read_expression(ctx);
            ObjectPropertyKind::new_object_property(SPAN, key, value, false, ctx)
        };

        let line_number = {
            let key = PropertyKey::new_static_identifier(SPAN, "lineNumber", ctx);
            let value = Expression::new_numeric_literal(span, line as f64, None, ctx);
            ObjectPropertyKind::new_object_property(SPAN, key, value, false, ctx)
        };

        let column_number = {
            let key = PropertyKey::new_static_identifier(SPAN, "columnNumber", ctx);
            let value = Expression::new_numeric_literal(span, column as f64, None, ctx);
            ObjectPropertyKind::new_object_property(SPAN, key, value, false, ctx)
        };

        Expression::new_object_expression(span, [filename, line_number, column_number], ctx)
    }

    pub fn get_filename_var_statement(&self, ctx: &TraverseCtx<'a>) -> Option<Statement<'a>> {
        let decl = self.get_filename_var_declarator(ctx)?;

        let var_decl = Statement::new_variable_declaration(
            SPAN,
            VariableDeclarationKind::Var,
            [decl],
            false,
            ctx,
        );
        Some(var_decl)
    }

    pub fn get_filename_var_declarator(
        &self,
        ctx: &TraverseCtx<'a>,
    ) -> Option<VariableDeclarator<'a>> {
        let filename_var = self.filename_var.as_ref()?;

        let id = filename_var.create_binding_pattern(ctx);
        let source_path = Str::from_str_in(&ctx.state.source_path.to_string_lossy(), ctx);
        let init = Expression::new_string_literal(SPAN, source_path, None, ctx);
        let decl = VariableDeclarator::new(SPAN, id, None, Some(init), false, ctx);
        Some(decl)
    }

    fn get_filename_var(&mut self, ctx: &mut TraverseCtx<'a>) -> &BoundIdentifier<'a> {
        self.filename_var.get_or_insert_with(|| {
            ctx.generate_uid_in_root_scope(FILE_NAME_VAR, SymbolFlags::FunctionScopedVariable)
        })
    }
}
