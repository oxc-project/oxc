use std::{
    borrow::Borrow,
    hash::{Hash, Hasher},
    marker::PhantomData,
    path::Path,
    sync::Arc,
};

use rustc_hash::FxHashMap;

use oxc_str::CompactStr;

use crate::ModuleRecord;

type ModulePair<'a> = (&'a CompactStr, &'a Arc<ModuleRecord>);

type FilterFn<'a> = dyn Fn(ModulePair, &ModuleRecord) -> bool + 'a;
type EventFn<'a> = dyn FnMut(ModuleGraphVisitorEvent, ModulePair, &ModuleRecord) + 'a;
type EnterFn<'a> = dyn FnMut(ModulePair, &ModuleRecord) + 'a;
type LeaveFn<'a> = dyn FnMut(ModulePair, &ModuleRecord) + 'a;

/// A shared module identified by its resolved path, so that records with the same
/// path are compared as equal.
#[derive(Debug)]
pub struct VisitedModule(Arc<ModuleRecord>);

impl PartialEq for VisitedModule {
    fn eq(&self, other: &Self) -> bool {
        self.0.resolved_absolute_path == other.0.resolved_absolute_path
    }
}

impl Eq for VisitedModule {}

impl Hash for VisitedModule {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.resolved_absolute_path.hash(state);
    }
}

impl Borrow<Path> for VisitedModule {
    fn borrow(&self) -> &Path {
        &self.0.resolved_absolute_path
    }
}

/// A builder for creating visitors that walk through the module graph
pub struct ModuleGraphVisitorBuilder<'a, T> {
    max_depth: u32,
    traversed: FxHashMap<VisitedModule, u32>,
    filter: Option<Box<FilterFn<'a>>>,
    event: Option<Box<EventFn<'a>>>,
    enter: Option<Box<EnterFn<'a>>>,
    leave: Option<Box<LeaveFn<'a>>>,
    _marker: PhantomData<T>,
}

/// Returning value of `visit_fold` closures, It will stop on returning a `Stop` variant,
/// Otherwise it would continue with the iteration.
pub enum VisitFoldWhile<T> {
    Stop(T),
    Next(T),
}

/// Indicates the type of event for `EventFn` closure.
pub enum ModuleGraphVisitorEvent {
    Enter,
    Leave,
}

impl<T> VisitFoldWhile<T> {
    pub fn is_done(&self) -> bool {
        matches!(self, Self::Stop(_))
    }

    pub fn into_inner(self) -> T {
        match self {
            Self::Stop(inner) | Self::Next(inner) => inner,
        }
    }
}

impl<'a, T> ModuleGraphVisitorBuilder<'a, T> {
    /// Sets the `self.max_depth`.
    #[must_use]
    pub fn max_depth(mut self, max_depth: u32) -> Self {
        self.max_depth = max_depth;
        self
    }

    /// Reuses a previous traversal's map, clearing its contents but retaining its capacity.
    #[must_use]
    pub fn reuse_traversed(mut self, mut traversed: FxHashMap<VisitedModule, u32>) -> Self {
        traversed.clear();
        self.traversed = traversed;
        self
    }

    /// Sets the filter closure.
    #[must_use]
    pub fn filter<F: (Fn(ModulePair, &ModuleRecord) -> bool) + 'a>(mut self, filter: F) -> Self {
        self.filter = Some(Box::new(filter));
        self
    }

    /// Sets the generic event closure.
    #[must_use]
    pub fn event<F: FnMut(ModuleGraphVisitorEvent, ModulePair, &ModuleRecord) + 'a>(
        mut self,
        event: F,
    ) -> Self {
        self.event = Some(Box::new(event));
        self
    }

    /// Behaves similar to a flat fold_while iteration.
    pub fn visit_fold<V: Fn(T, ModulePair, &ModuleRecord) -> VisitFoldWhile<T>>(
        self,
        initial_value: T,
        module: &ModuleRecord,
        visit: V,
    ) -> ModuleGraphVisitResult<T> {
        let mut visitor = ModuleGraphVisitor {
            traversed: self.traversed,
            depth: 0,
            max_depth: self.max_depth,
            depth_limited: self.max_depth != u32::MAX,
        };
        let filter = self.filter.unwrap_or_else(|| Box::new(|_, _| true));
        let event = self.event.unwrap_or_else(|| Box::new(|_, _, _| {}));
        let enter = self.enter.unwrap_or_else(|| Box::new(|_, _| {}));
        let leave = self.leave.unwrap_or_else(|| Box::new(|_, _| {}));
        let result =
            visitor.filter_fold_while(initial_value, module, filter, visit, event, enter, leave);

        ModuleGraphVisitResult::with_result(result, visitor)
    }
}

impl<T> Default for ModuleGraphVisitorBuilder<'_, T> {
    fn default() -> Self {
        Self {
            max_depth: u32::MAX,
            traversed: FxHashMap::default(),
            filter: None,
            event: None,
            enter: None,
            leave: None,
            _marker: std::marker::PhantomData {},
        }
    }
}

pub struct ModuleGraphVisitResult<T> {
    pub result: T,
    pub traversed: FxHashMap<VisitedModule, u32>,
    pub _max_depth: u32,
}

impl<T> ModuleGraphVisitResult<T> {
    fn with_result(result: T, visitor: ModuleGraphVisitor) -> Self {
        Self { result, traversed: visitor.traversed, _max_depth: visitor.max_depth }
    }
}

#[derive(Debug)]
struct ModuleGraphVisitor {
    /// Minimum depth each module has been visited at, with `u32::MAX` as the unlimited depth.
    traversed: FxHashMap<VisitedModule, u32>,
    depth: u32,
    max_depth: u32,
    /// Depth cuts only whole subtrees of a bounded walk, where a module can be worth
    /// revisiting at a smaller depth; unlimited walks are complete on first visit.
    depth_limited: bool,
}

impl ModuleGraphVisitor {
    fn filter_fold_while<
        T,
        Filter: Fn(ModulePair, &ModuleRecord) -> bool,
        Fold: FnMut(T, ModulePair, &ModuleRecord) -> VisitFoldWhile<T>,
        EventMod: FnMut(ModuleGraphVisitorEvent, ModulePair, &ModuleRecord),
        EnterMod: FnMut(ModulePair, &ModuleRecord),
        LeaveMod: FnMut(ModulePair, &ModuleRecord),
    >(
        &mut self,
        initial_value: T,
        module_record: &ModuleRecord,
        filter: Filter,
        mut fold: Fold,
        mut event: EventMod,
        mut enter: EnterMod,
        mut leave: LeaveMod,
    ) -> T {
        self.filter_fold_recursive(
            VisitFoldWhile::Next(initial_value),
            module_record,
            &filter,
            &mut fold,
            &mut event,
            &mut enter,
            &mut leave,
        )
        .into_inner()
    }

    fn filter_fold_recursive<
        T,
        Filter: Fn(ModulePair, &ModuleRecord) -> bool,
        Fold: FnMut(T, ModulePair, &ModuleRecord) -> VisitFoldWhile<T>,
        EventMod: FnMut(ModuleGraphVisitorEvent, ModulePair, &ModuleRecord),
        EnterMod: FnMut(ModulePair, &ModuleRecord),
        LeaveMod: FnMut(ModulePair, &ModuleRecord),
    >(
        &mut self,
        mut accumulator: VisitFoldWhile<T>,
        module_record: &ModuleRecord,
        filter: &Filter,
        fold: &mut Fold,
        event: &mut EventMod,
        enter: &mut EnterMod,
        leave: &mut LeaveMod,
    ) -> VisitFoldWhile<T> {
        // Too deep to expand this module's imports. Returning without folding an entry of it
        // keeps the caller walking its siblings, instead of ending the whole walk here.
        if self.depth > self.max_depth {
            return accumulator;
        }

        let entries = module_record.sorted_loaded_modules();
        for (key, weak_module_record) in entries.iter() {
            let loaded_module_record = weak_module_record.upgrade().unwrap();

            let pair = (key, &loaded_module_record);

            if !filter(pair, module_record) {
                continue;
            }

            let path = loaded_module_record.resolved_absolute_path.as_path();
            // A module cut off by the depth limit on its first, deep visit must still be
            // expanded when reached later at a smaller depth, where more of its subtree is
            // inside the limit. Unlimited walks are complete on first visit, so one visit
            // suffices there.
            if self
                .traversed
                .get(path)
                .is_some_and(|visited_at| !self.depth_limited || *visited_at <= self.depth)
            {
                continue;
            }
            self.traversed.insert(VisitedModule(Arc::clone(&loaded_module_record)), self.depth);

            self.depth += 1;

            event(ModuleGraphVisitorEvent::Enter, pair, module_record);
            enter(pair, module_record);

            accumulator = fold(accumulator.into_inner(), pair, module_record);
            if accumulator.is_done() {
                break;
            }

            accumulator =
                self.filter_fold_recursive(accumulator, pair.1, filter, fold, event, enter, leave);
            if accumulator.is_done() {
                break;
            }

            event(ModuleGraphVisitorEvent::Leave, pair, module_record);
            leave(pair, module_record);

            self.depth -= 1;
        }

        accumulator
    }
}

#[test]
fn test_reuse_traversed_clears_contents_and_retains_capacity() {
    use std::path::PathBuf;

    let mut root = ModuleRecord::default();
    root.resolved_absolute_path = PathBuf::from("root.js");
    let root = Arc::new(root);
    let mut dependency = ModuleRecord::default();
    dependency.resolved_absolute_path = PathBuf::from("dependency.js");
    let dependency = Arc::new(dependency);
    root.write_loaded_modules()
        .insert(CompactStr::from("./dependency.js"), Arc::downgrade(&dependency));
    dependency.write_loaded_modules().insert(CompactStr::from("./root.js"), Arc::downgrade(&root));

    let mut traversed = FxHashMap::default();
    traversed.reserve(16);
    traversed.insert(VisitedModule(Arc::clone(&dependency)), u32::MAX);
    let capacity = traversed.capacity();

    for stop_early in [true, false, true, false] {
        let builder = ModuleGraphVisitorBuilder::default().reuse_traversed(traversed);
        assert!(builder.traversed.is_empty());
        assert_eq!(builder.traversed.capacity(), capacity);
        assert_eq!(Arc::strong_count(&root), 1);
        assert_eq!(Arc::strong_count(&dependency), 1);

        let result = builder.visit_fold(0, &root, |count, _, _| {
            if stop_early {
                VisitFoldWhile::Stop(count + 1)
            } else {
                VisitFoldWhile::Next(count + 1)
            }
        });
        let expected = if stop_early { 1 } else { 2 };
        assert_eq!(result.result, expected);
        assert_eq!(result.traversed.len(), expected);
        assert_eq!(result.traversed.capacity(), capacity);
        traversed = result.traversed;
    }
}
