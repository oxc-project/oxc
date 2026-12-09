//! Words: which spellings are keywords here (contextual keywords), the statement keywords,
//! plain names, and member keys with their modifiers.

use oxc_simd::{BASELINE, cpu_version};

use crate::token::{KW_KIND_BASE, OP_KIND_BASE, matches_tk, tk};

use crate::pipeline::disambiguate::{
    common::{Prev, TokensView},
    type_context::{arrow_type_params_at, keyword_type},
};

use super::{
    frame::{Declarator, FrameKind, MOD_ASYNC, MOD_STATIC, Member, RegionRule, StmtReg},
    walker::{Expect, Walk},
};

/// Is the `let` at `pos` right after a do-while with a block body, `do {} while (a)`, where a
/// statement list goes on?
#[cpu_version(Generic)]
fn after_do_while(tokens: &TokensView, pos: usize) -> bool {
    let cpu = BASELINE;

    // The opener of the group that `closer` ends right before `p`.
    let group_before = |p: usize, closer: u8| match tokens.prev_token(p, cpu) {
        Prev::Op(q, c) if c == closer => tokens.match_delim_back(q, cpu),
        _ => None,
    };
    let Some(head) = group_before(pos, b')') else {
        return false;
    };
    let Prev::Word(w, tk!(KwWhile)) = tokens.prev_token(head, cpu) else {
        return false;
    };
    group_before(w, b'}')
        .is_some_and(|body| matches!(tokens.prev_token(body, cpu), Prev::Word(_, tk!(KwDo))))
}

#[rustfmt::skip::macros(matches_tk, tk)]
impl Walk {
    /// Step the word at `pos`; returns its end.
    #[cpu_version(Generic)]
    pub(super) fn step_word(&mut self, tokens: &TokensView, pos: usize) -> usize {
        let cpu = BASELINE;

        let end = tokens.next_start(pos + 1, cpu);
        let kw = if self.after_dot {
            0
        } else {
            match tokens.word_kw(pos, end - pos, cpu) {
                // JavaScript lexes `using` as a name, but it declares as in TypeScript.
                0 if !tokens.is_ts && tokens.ident_is(pos, b"using", cpu) => tk!(KwUsing),
                kw => kw,
            }
        };

        if self.in_type() {
            self.type_word(kw);
            return end;
        }
        if kw == tk!(KwAwait) {
            // `for await (`: the `await` belongs to the head.
            if self.prev_kw == tk!(KwFor) {
                return end;
            }
            // `await using x`: the `await` belongs to the declaration.
            let nx = tokens.peek(end, cpu);
            if nx.kind == tk!(Ident)
                && tokens.ident_is(nx.pos, b"using", cpu)
                && self.using_binds(tokens, nx.pos + 5, true)
            {
                self.prev_kw = tk!(KwAwait);
                return end;
            }
        }
        let kw = self.resolve_keyword(tokens, pos, end, kw);

        // Member keys in object literals / class bodies.
        if matches!(self.top_kind(), FrameKind::Object | FrameKind::ClassBody)
            && self.top().member == Member::KeyPos
        {
            return self.member_word(tokens, pos, end, kw);
        }
        if self.declared_name(kw) {
            return end;
        }
        self.keyword_word(tokens, end, kw);
        end
    }

    /// A word inside a type: a prefix or infix type keyword, else a type atom.
    #[cpu_version(Generic)]
    fn type_word(&mut self, kw: u8) {
        let cpu = BASELINE;

        match kw {
            tk!(
                KwKeyof | KwTypeof | KwReadonly | KwUnique | KwInfer | KwAbstract | KwNew
                | KwAsserts | KwImport | KwExtends | KwIs | KwIn | KwAs | KwSatisfies
            ) => {
                self.type_operator();
                self.prev_kw = kw;
                if kw == tk!(KwExtends) {
                    // A conditional type: the `?` and `:` to come belong to the type, not to an
                    // enclosing expression.
                    if let Some(i) = self.region_index() {
                        self.frames[i].open_questions += 1;
                    }
                }
            }
            _ => {
                // A statement keyword right after a completed type is an error on the same line
                // and was handled by the break rule on a new one; read it as an atom.
                let query = self.prev_kw == tk!(KwTypeof);
                self.type_atom(false);
                // A name takes type arguments, a keyword type only in a type query.
                self.no_type_args = keyword_type(kw, cpu) && !query;
            }
        }
    }

    /// Is the word at `pos`, with keyword code `kw`, a keyword here? A contextual keyword (`yield`,
    /// `await`, `of`, `let`, `using`, `async`, the TypeScript declaration words, `as`,
    /// `satisfies`, `static`, `implements`, `from`) is a plain name (0) unless its position and
    /// the token after it say otherwise; every other code stands, except in an import or export
    /// clause.
    #[cpu_version(Generic)]
    fn resolve_keyword(&mut self, tokens: &TokensView, pos: usize, end: usize, kw: u8) -> u8 {
        let cpu = BASELINE;

        if kw == 0 {
            return 0;
        }
        // In an import or export clause every word but `from` is a name: `export * as default`.
        if self.top_kind() == FrameKind::ModuleSpec
            || (kw != tk!(KwFrom) && matches!(self.stmt_reg(), StmtReg::Import | StmtReg::Export))
        {
            return 0;
        }
        let keyword = match kw {
            tk!(KwYield | KwAwait) => self.scoped_keyword(kw == tk!(KwYield)),
            tk!(KwOf) => {
                // tsc reads of after any value that ends the first expression of the head.
                self.top_kind() == FrameKind::Head
                    && !self.top().of_closed
                    && !self.operand_allowed()
            }
            tk!(KwLet) => {
                // A binding follows: a pattern, or a name that is not a reserved word.
                let nx = tokens.peek(end, cpu);
                let binding = (nx.kind == tk!(Ident)
                    && !(KW_KIND_BASE..=tk!(KwWith)).contains(&tokens.ident_kw(nx.pos, cpu)))
                    || (nx.kind >= OP_KIND_BASE && matches!(nx.byte, b'[' | b'{'));
                // `if (a) let` then a line break: no declaration can be the body, so JavaScript
                // reads a name (tsc a declaration, with an error). A do-while's `(a)` opens no body.
                let body_name = !tokens.is_ts
                    && self.stmt_body
                    && tokens.line_break_between(end, nx.pos, cpu)
                    && !after_do_while(tokens, pos);
                binding
                    && !body_name
                    && (self.at_stmt_start() || self.top_kind() == FrameKind::Head)
            }
            tk!(KwUsing) => self.using_binds(tokens, end, self.prev_kw == tk!(KwAwait)),
            tk!(KwAsync) => {
                // `async` is a modifier only when the next token is on the same line and continues
                // a function / arrow head.
                let nx = tokens.peek(end, cpu);
                (matches_tk!(nx.kind, Ident | String | Number | PrivateIdent)
                    || (nx.kind >= OP_KIND_BASE
                        && (matches!(nx.byte, b'(' | b'*' | b'[')
                            || (nx.byte == b'<'
                                && tokens.is_ts
                                && arrow_type_params_at(tokens, nx.pos)))))
                    && !tokens.line_break_between(end, nx.pos, cpu)
            }
            tk!(KwType | KwInterface | KwNamespace | KwModule | KwDeclare) => {
                // Statement-level TS declarations only.
                let nx = tokens.peek(end, cpu);
                let at_stmt = self.at_stmt_start()
                    || self.prev_kw == tk!(KwDefault)
                    || (kw == tk!(KwNamespace) && self.stmt_reg() == StmtReg::ExportAs);
                tokens.is_ts
                    && matches_tk!(nx.kind, Ident | String)
                    && !tokens.line_break_between(end, nx.pos, cpu)
                    && at_stmt
            }
            tk!(KwAs | KwSatisfies) => {
                // Only after a value in an expression, in TS; `export as` opens `export as
                // namespace X`.
                let export_as = kw == tk!(KwAs) && self.prev_kw == tk!(KwExport);
                export_as || (tokens.is_ts && !self.operand_allowed())
            }
            tk!(KwStatic) => {
                self.top_kind() == FrameKind::ClassBody && self.top().member == Member::KeyPos
            }
            tk!(KwImplements) => self.top_kind() == FrameKind::ClassHead,
            tk!(KwFrom) => matches!(self.stmt_reg(), StmtReg::Import | StmtReg::Export),
            _ => true,
        };
        if keyword { kw } else { 0 }
    }

    /// Is the `using` ending at end a declaration keyword? A name must follow on its line. In a for
    /// head `using of` declares only before `=`, `;` or `:`, unless an `await` came first (tsc).
    #[cpu_version(Generic)]
    fn using_binds(&self, tokens: &TokensView, end: usize, allow_of: bool) -> bool {
        let cpu = BASELINE;

        let nx = tokens.peek(end, cpu);
        let head = self.for_head();
        if nx.kind != tk!(Ident) || !(self.at_stmt_start() || head) {
            return false;
        }
        if head && !allow_of && tokens.ident_is(nx.pos, b"of", cpu) {
            let n2 = tokens.peek(nx.pos + 2, cpu);
            return n2.kind >= OP_KIND_BASE
                && (matches!(n2.byte, b';' | b':')
                    || (n2.byte == b'=' && !matches!(tokens.src[n2.pos + 1], b'=' | b'>')));
        }
        !tokens.line_break_between(end, nx.pos, cpu)
    }

    /// Inside a for head, before its first `;`, `of` or `in`.
    #[cpu_version(Generic)]
    fn for_head(&self) -> bool {
        self.top_kind() == FrameKind::Head && !self.top().of_closed
    }

    /// True when a statement register takes the word as its name (break label, type X, import x).
    #[cpu_version(Generic)]
    fn declared_name(&mut self, kw: u8) -> bool {
        match self.stmt_reg() {
            StmtReg::Break => {
                // break label, export as namespace N: the statement is complete.
                self.set_stmt_reg(StmtReg::None);
                self.value_done();
                self.stmt_done = true;
                self.after_statement();
            }
            StmtReg::ExportAs if kw == tk!(KwNamespace) => {
                self.set_stmt_reg(StmtReg::Break);
                self.set_operand();
                self.prev_kw = tk!(KwNamespace);
            }
            _ => return false,
        }
        true
    }

    /// The transition of the keyword `kw` (0: a plain name) in expression or statement position.
    #[cpu_version(Generic)]
    fn keyword_word(&mut self, tokens: &TokensView, end: usize, kw: u8) {
        let cpu = BASELINE;

        match kw {
            tk!(KwFunction) => {
                let value = self.expression_start();
                let is_async = self.prev_kw == tk!(KwAsync);
                let f = self.push(FrameKind::FnHead);
                f.is_value = value;
                f.is_async = is_async;
                self.value_done();
                self.prev_kw = tk!(KwFunction);
            }
            tk!(KwClass) => {
                // Right after decorators that began an expression: `x = @dec class {}`.
                let decorated = std::mem::take(&mut self.top_mut().decorated);
                let value = (decorated && !self.operand_allowed()) || self.expression_start();
                let f = self.push(FrameKind::ClassHead);
                f.is_value = value;
                self.value_done();
                self.prev_kw = tk!(KwClass);
            }
            tk!(KwIf | KwWhile | KwFor | KwWith | KwSwitch | KwCatch) => {
                self.keyword(kw);
                if kw == tk!(KwCatch) {
                    // `catch {` without a binding.
                    self.expect = Expect::Statement;
                }
            }
            tk!(KwElse | KwDo | KwTry | KwFinally | KwDeclare) => {
                self.expect = Expect::Statement;
                self.clear_prev();
                self.prev_kw = kw;
                self.stmt_body = matches_tk!(kw, KwElse | KwDo);
            }
            tk!(
                KwReturn | KwThrow | KwYield | KwAwait | KwTypeof | KwVoid | KwDelete | KwNew | KwIn
                | KwInstanceof | KwOf | KwDebugger | KwExtends | KwImplements | KwFrom
            ) => {
                if self.top_kind() == FrameKind::Head
                    && matches_tk!(kw, KwOf | KwIn)
                    && self.top().open_questions == 0
                {
                    let f = self.top_mut();
                    f.of_closed = true;
                    f.declarator = Declarator::None;
                }
                self.keyword(kw);
            }
            tk!(KwCase) => {
                self.set_stmt_reg(StmtReg::Case);
                self.keyword(tk!(KwCase));
            }
            tk!(KwDefault) => {
                let export = self.prev_kw == tk!(KwExport);
                self.set_stmt_reg(if export { StmtReg::None } else { StmtReg::Case });
                self.keyword(kw);
                self.export_default = export;
            }
            tk!(KwBreak | KwContinue) => {
                self.set_stmt_reg(StmtReg::Break);
                self.keyword(kw);
            }
            tk!(KwVar | KwConst | KwLet | KwUsing) => {
                if self.top_kind().is_stmt_holder() || self.for_head() {
                    self.top_mut().declarator = Declarator::Binding;
                }
                self.keyword(kw);
            }
            tk!(KwImport) => {
                let nx = tokens.peek(end, cpu);
                if nx.kind >= OP_KIND_BASE && matches!(nx.byte, b'(' | b'.') {
                    // `import(...)` / `import.meta`: an expression.
                    self.value_done();
                    self.prev_kw = tk!(KwImport);
                } else {
                    self.set_stmt_reg(StmtReg::Import);
                    self.keyword(tk!(KwImport));
                }
            }
            tk!(KwExport) => {
                // Only a clause (export {, export *, export type {) keeps the register.
                let mut nx = tokens.peek(end, cpu);
                if nx.kind == tk!(Ident) && tokens.ident_is(nx.pos, b"type", cpu) {
                    nx = tokens.peek(nx.pos + 4, cpu);
                }
                let clause = nx.kind >= OP_KIND_BASE && matches!(nx.byte, b'{' | b'*');
                self.set_stmt_reg(if clause { StmtReg::Export } else { StmtReg::None });
                self.keyword(tk!(KwExport));
                // What follows is read at statement position, as a declaration.
                self.expect = Expect::Statement;
            }
            tk!(KwAs) => {
                if self.prev_kw == tk!(KwExport) {
                    self.set_stmt_reg(StmtReg::ExportAs);
                    self.keyword(tk!(KwAs));
                } else {
                    self.open_region(RegionRule::Expr);
                    self.prev_kw = tk!(KwAs);
                }
            }
            tk!(KwSatisfies) => {
                self.open_region(RegionRule::Expr);
                self.prev_kw = tk!(KwSatisfies);
            }
            tk!(KwAsync) => {
                // A modifier: the function or arrow it modifies decides expression-ness, so it is
                // transparent.
                let export_default = self.export_default;
                self.clear_prev();
                self.prev_kw = tk!(KwAsync);
                self.export_default = export_default;
            }
            tk!(KwType) => {
                self.set_stmt_reg(StmtReg::TypeName);
                self.keyword(tk!(KwType));
            }
            tk!(KwInterface) => {
                // Same head frame as a class: `extends`, `<` and the body may follow on later
                // lines.
                self.push(FrameKind::ClassHead).is_interface = true;
                self.value_done();
                self.prev_kw = tk!(KwInterface);
            }
            tk!(KwModule) if self.prev_kw == tk!(KwDeclare) => {
                // A declared module may have no body.
                self.keyword(kw);
                self.set_stmt_reg(StmtReg::DeclareModule);
            }
            tk!(KwNamespace | KwModule) => {
                // A namespace body is never async: `namespace N { await / 2 }` divides.
                self.push(FrameKind::FnHead);
                self.value_done();
            }
            _ => {
                // A plain name, or any other keyword spelling used as one.
                self.plain_word();
            }
        }
    }

    /// A plain identifier (or keyword used as a name) in expression / statement position.
    #[cpu_version(Generic)]
    fn plain_word(&mut self) {
        // `async x => ...`: remember the modifier for the arrow.
        let is_async = self.prev_kw == tk!(KwAsync);
        self.value_done();
        self.arrow_async = is_async;
    }

    /// A word at member-key position of an object literal or class body.
    #[cpu_version(Generic)]
    fn member_word(&mut self, tokens: &TokensView, pos: usize, end: usize, kw: u8) -> usize {
        let cpu = BASELINE;

        // A decorator name, dotted or not, comes before the key.
        if self.after_dot || matches!(tokens.prev_token(pos, cpu), Prev::Op(_, b'@')) {
            self.value_done();
            return end;
        }
        let is_class = self.top_kind() == FrameKind::ClassBody;
        // Modifiers apply when a key can follow on the same line.
        let nx = tokens.peek(end, cpu);
        let key_follows_any_line =
            matches_tk!(nx.kind, Ident | String | Number | BigInt | PrivateIdent)
                || (nx.kind >= OP_KIND_BASE && matches!(nx.byte, b'[' | b'*' | b'#'));
        let key_follows = key_follows_any_line && !tokens.line_break_between(end, nx.pos, cpu);
        if kw == tk!(KwAsync) && key_follows {
            self.top_mut().mods |= MOD_ASYNC;
            self.operand_done();
            return end;
        }
        if is_class && kw == tk!(KwStatic) {
            if nx.kind >= OP_KIND_BASE && nx.byte == b'{' {
                self.top_mut().mods |= MOD_STATIC;
                self.keyword(tk!(KwStatic));
                return end;
            }
            if key_follows_any_line {
                self.top_mut().mods |= MOD_STATIC;
                self.operand_done();
                return end;
            }
        }
        if is_class
            && matches_tk!(
                kw,
                KwPublic | KwPrivate | KwProtected | KwReadonly | KwAbstract | KwOverride
                | KwDeclare | KwAccessor
            )
            && key_follows_any_line
        {
            self.operand_done();
            return end;
        }
        if kw == 0
            && (tokens.ident_is(pos, b"get", cpu) || tokens.ident_is(pos, b"set", cpu))
            && key_follows_any_line
        {
            self.operand_done();
            return end;
        }
        // The key itself.
        self.top_mut().member = Member::KeySeen;
        self.value_done();
        end
    }
}
