use std::{collections::BTreeSet, rc::Rc};

use super::{CowRadixTree, FxHashSet};

#[test]
fn harvest_matches_a_full_walk_when_a_retired_leaf_address_is_reused() {
    let mut visited = FxHashSet::default();
    let mut harvested = BTreeSet::new();
    let mut full = BTreeSet::new();
    let mut harvest = |tree: &CowRadixTree<u32>| {
        tree.for_each_dedup(&mut visited, |key, &value| {
            harvested.insert((key, value));
        });
        tree.for_each(|key, &value| {
            full.insert((key, value));
        });
    };

    let mut first = CowRadixTree::new();
    first.insert(0, 10);
    let address = Rc::as_ptr(first.root.as_ref().unwrap());
    harvest(&first);

    let mut second = first.clone();
    second.insert(0, 20);
    harvest(&second);

    // Reinitialize the retired leaf in its original allocation to force address
    // reuse regardless of allocator or test execution order.
    let mut third = first;
    *third.get_mut(0).unwrap() = 30;
    assert_eq!(Rc::as_ptr(third.root.as_ref().unwrap()), address);
    harvest(&third);

    assert_eq!(harvested, full);
}
