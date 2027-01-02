use std::{
    hash::{Hash, Hasher},
    marker::PhantomData,
    sync::Arc,
};

use rustc_hash::FxHashSet;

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
pub struct VisitedModule(Arc<ModuleRecord>, u64);

impl PartialEq for VisitedModule {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
            || self.0.resolved_absolute_path == other.0.resolved_absolute_path
    }
}

impl Eq for VisitedModule {}

impl Hash for VisitedModule {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.1.hash(state);
    }
}

/// A builder for creating visitors that walk through the module graph
pub struct ModuleGraphVisitorBuilder<'a, T> {
    max_depth: u32,
    traversed: FxHashSet<VisitedModule>,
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

    /// Reuses a previous traversal's set, clearing its contents but retaining its capacity.
    #[must_use]
    pub fn reuse_traversed(mut self, mut traversed: FxHashSet<VisitedModule>) -> Self {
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
        let mut visitor =
            ModuleGraphVisitor { traversed: self.traversed, depth: 0, max_depth: self.max_depth };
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
            traversed: FxHashSet::default(),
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
    pub traversed: FxHashSet<VisitedModule>,
    pub _max_depth: u32,
}

impl<T> ModuleGraphVisitResult<T> {
    fn with_result(result: T, visitor: ModuleGraphVisitor) -> Self {
        Self { result, traversed: visitor.traversed, _max_depth: visitor.max_depth }
    }
}

#[derive(Debug)]
struct ModuleGraphVisitor {
    traversed: FxHashSet<VisitedModule>,
    depth: u32,
    max_depth: u32,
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
        let entries = module_record.sorted_loaded_modules();
        for entry in entries.iter() {
            if self.depth > self.max_depth {
                return VisitFoldWhile::Stop(accumulator.into_inner());
            }

            let loaded_module_record = entry.target.upgrade().unwrap();

            let pair = (&entry.specifier, &loaded_module_record);

            if !filter(pair, module_record) {
                continue;
            }

            if !self
                .traversed
                .insert(VisitedModule(Arc::clone(&loaded_module_record), entry.path_hash))
            {
                continue;
            }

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
    use std::{hash::BuildHasher, path::PathBuf};

    let mut root = ModuleRecord::default();
    root.resolved_absolute_path = PathBuf::from("root.js");
    let root = Arc::new(root);
    let mut dependency = ModuleRecord::default();
    dependency.resolved_absolute_path = PathBuf::from("dir/dependency.js");
    let dependency = Arc::new(dependency);
    root.write_loaded_modules()
        .insert(CompactStr::from("./dependency.js"), Arc::downgrade(&dependency));
    dependency.write_loaded_modules().insert(CompactStr::from("./root.js"), Arc::downgrade(&root));

    let mut alias = ModuleRecord::default();
    alias.resolved_absolute_path = PathBuf::from("dir/./dependency.js");
    let alias = Arc::new(alias);
    root.write_loaded_modules().insert(CompactStr::from("alias"), Arc::downgrade(&alias));

    let mut traversed = FxHashSet::default();
    traversed.reserve(16);
    traversed.insert(VisitedModule(
        Arc::clone(&dependency),
        rustc_hash::FxBuildHasher.hash_one(&dependency.resolved_absolute_path),
    ));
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
