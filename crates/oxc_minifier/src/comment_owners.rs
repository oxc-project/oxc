use oxc_ast::ast::{Comment, CommentPlacement, Directive, Program, Statement};
use oxc_syntax::node::NodeId;

use crate::generated::ancestor::Ancestor;

pub struct PreservedComments {
    owners: Vec<(NodeId, usize)>,
    lists: Vec<StatementList>,
    extracted_effects: Vec<(NodeId, NodeId)>,
}

struct StatementList {
    parent: NodeId,
    end: CommentPlacement,
    original: Vec<NodeId>,
    surviving: Vec<NodeId>,
}

fn list_owner<'a, 't>(parent: Ancestor<'a, 't>) -> (NodeId, CommentPlacement, &'t [Directive<'a>]) {
    match parent {
        Ancestor::ProgramBody(body) => {
            (NodeId::ROOT, CommentPlacement::Trailing, body.directives())
        }
        Ancestor::FunctionBodyStatements(body) => {
            (body.node_id().get(), CommentPlacement::Dangling, body.directives())
        }
        Ancestor::BlockStatementBody(body) => {
            (body.node_id().get(), CommentPlacement::Dangling, &[])
        }
        Ancestor::StaticBlockBody(body) => (body.node_id().get(), CommentPlacement::Dangling, &[]),
        Ancestor::SwitchCaseConsequent(case) => {
            (case.node_id().get(), CommentPlacement::Trailing, &[])
        }
        Ancestor::TSModuleBlockBody(body) => {
            (body.node_id().get(), CommentPlacement::Dangling, &[])
        }
        _ => unreachable!(),
    }
}

impl PreservedComments {
    pub(crate) fn new(comments: &[Comment]) -> Self {
        let mut owners = Vec::new();
        for (index, comment) in comments.iter().enumerate() {
            if (comment.is_legal() || comment.is_coverage_ignore_file())
                && comment.placement == CommentPlacement::Leading
                && let Some(owner) = comment.node_id.get()
                && owner != NodeId::ROOT
            {
                owners.push((owner, index));
            }
        }
        owners.sort_unstable_by_key(|&(owner, _)| owner);
        Self { owners, lists: Vec::new(), extracted_effects: Vec::new() }
    }

    pub(crate) fn record_list(&mut self, parent: Ancestor<'_, '_>, statements: &[Statement<'_>]) {
        if self.owners.is_empty() {
            return;
        }
        let (parent, end, directives) = list_owner(parent);
        let mut ids = directives
            .iter()
            .map(Directive::node_id)
            .chain(statements.iter().map(Statement::node_id));
        if let Some(first) =
            ids.find(|id| self.owners.binary_search_by_key(id, |&(owner, _)| owner).is_ok())
        {
            let original = std::iter::once(first).chain(ids).collect();
            self.lists.push(StatementList { parent, end, original, surviving: Vec::new() });
        }
    }

    pub(crate) fn sort_lists(&mut self) {
        self.lists.sort_unstable_by_key(|list| list.parent);
    }

    pub(crate) fn record_effect(&mut self, declaration: NodeId, effect: &Statement<'_>) {
        if !self.lists.is_empty() {
            self.extracted_effects.push((declaration, effect.node_id()));
        }
    }

    pub(crate) fn update_list(&mut self, parent: Ancestor<'_, '_>, statements: &[Statement<'_>]) {
        if self.lists.is_empty() || parent.is_program() {
            return;
        }
        let (parent, _, directives) = list_owner(parent);
        let Ok(index) = self.lists.binary_search_by_key(&parent, |list| list.parent) else {
            return;
        };
        let surviving = &mut self.lists[index].surviving;
        surviving.clear();
        surviving.extend(directives.iter().map(Directive::node_id));
        surviving.extend(statements.iter().map(Statement::node_id));
    }

    pub(crate) fn apply(&mut self, program: &mut Program<'_>) {
        self.extracted_effects.sort_unstable();
        for list in &mut self.lists {
            if list.parent == NodeId::ROOT {
                list.surviving.extend(program.directives.iter().map(Directive::node_id));
                list.surviving.extend(program.body.iter().map(Statement::node_id));
            }
            list.surviving.sort_unstable();
            let mut next = None;
            for &id in list.original.iter().rev() {
                let survives = list.surviving.binary_search(&id).is_ok();
                if survives {
                    next = Some(id);
                }
                let effects = self.extracted_effects.partition_point(|&(from, _)| from < id);
                for &(from, effect) in &self.extracted_effects[effects..] {
                    if from != id {
                        break;
                    }
                    if list.surviving.binary_search(&effect).is_ok() {
                        next = Some(effect);
                        break;
                    }
                }
                if survives {
                    continue;
                }
                let start = self.owners.partition_point(|&(owner, _)| owner < id);
                for &(owner, index) in &self.owners[start..] {
                    if owner != id {
                        break;
                    }
                    let comment = &mut program.comments[index];
                    if comment.node_id.get() != Some(id) {
                        continue;
                    }
                    comment.node_id.set(Some(next.unwrap_or(list.parent)));
                    if next.is_none() {
                        comment.placement = list.end;
                    }
                }
            }
        }
    }
}
