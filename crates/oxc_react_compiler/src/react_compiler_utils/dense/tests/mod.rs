use std::{
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
};

use super::{CowRadixTree, RADIX_BITS, RadixNode};

mod histories;
mod sharing;

#[test]
fn harvest_matches_a_full_walk_when_a_retired_leaf_address_is_reused() {
    let mut harvested = BTreeSet::new();
    let mut full = BTreeSet::new();
    let mut harvest = |tree: &CowRadixTree<u32>, previous: Option<&CowRadixTree<u32>>| {
        tree.for_each_unshared(previous, |key, &value| {
            harvested.insert((key, value));
        });
        tree.for_each(|key, &value| {
            full.insert((key, value));
        });
    };

    let mut first = CowRadixTree::new();
    first.insert(0, 10);
    let address = Rc::as_ptr(first.root.as_ref().unwrap());
    harvest(&first, None);

    let mut second = first.clone();
    second.insert(0, 20);
    harvest(&second, Some(&first));

    // Reinitialize the retired leaf in its original allocation to force address
    // reuse regardless of allocator or test execution order.
    let mut third = first;
    *third.get_mut(0).unwrap() = 30;
    assert_eq!(Rc::as_ptr(third.root.as_ref().unwrap()), address);
    harvest(&third, Some(&second));

    assert_eq!(harvested, full);
}

#[test]
fn harvest_skips_shared_subtrees_across_height_changes() {
    let mut low = CowRadixTree::new();
    low.insert(15, 1);
    let mut high = low.clone();
    high.insert(u32::MAX, 2);

    let mut visited = Vec::new();
    high.for_each_unshared(Some(&low), |k, &v| visited.push((k, v)));
    assert_eq!(visited, [(u32::MAX, 2)]);
    low.for_each_unshared(Some(&high), |_, _| panic!("revisited the shared leaf"));

    let mut sibling = low.clone();
    sibling.insert(16, 3);
    let mut join = high.clone();
    join.merge_with_fn(&sibling, |_, _| false);
    let mut harvested = BTreeSet::new();
    let mut full = BTreeSet::new();
    for (state, previous) in
        [(&low, &[][..]), (&high, &[&low]), (&sibling, &[&low]), (&join, &[&high, &sibling])]
    {
        state.for_each_unshared(previous.iter().copied(), |k, &v| {
            harvested.insert((k, v));
        });
        state.for_each(|k, &v| {
            full.insert((k, v));
        });
        assert_eq!(harvested, full);
    }
}

type Tree = CowRadixTree<u8>;
type Model = BTreeMap<u32, u8>;

fn from_model(model: &Model) -> Tree {
    let mut tree = Tree::new();
    for (&k, &v) in model {
        tree.insert(k, v);
    }
    tree
}

fn assert_canonical(tree: &Tree, model: &Model) {
    fn check(node: &RadixNode<u8>, shift: u32) {
        match node {
            RadixNode::Leaf(slots) => {
                assert_eq!(shift, 0);
                assert!(slots.iter().any(Option::is_some));
            }
            RadixNode::Branch(children) => {
                assert!(shift >= RADIX_BITS);
                assert!(children.iter().any(Option::is_some));
                for child in children.iter().flatten() {
                    check(child, shift - RADIX_BITS);
                }
            }
        }
    }
    // Derive the minimal root height from the largest model key, independently
    // of the tree's shift calculation and root canonicalization.
    let highest_bit = model.last_key_value().and_then(|(k, _)| k.checked_ilog2()).unwrap_or(0);
    assert_eq!(tree.shift, highest_bit / RADIX_BITS * RADIX_BITS);
    assert_eq!(tree.root.is_none(), model.is_empty());
    if let Some(root) = &tree.root {
        check(root, tree.shift);
    }
}

fn assert_entries(tree: &Tree, model: &Model) {
    let mut entries = Vec::new();
    tree.for_each(|k, &v| entries.push((k, v)));
    assert_eq!(entries, model.iter().map(|(&k, &v)| (k, v)).collect::<Vec<_>>());
}

fn assert_matches(tree: &Tree, model: &Model) {
    assert_canonical(tree, model);
    assert_entries(tree, model);
    assert_eq!(tree.is_empty(), model.is_empty());
    assert_eq!(tree.has_single_entry(), model.len() == 1);
    for key in boundary_keys() {
        assert_eq!(tree.contains_key(key), model.contains_key(&key));
        assert_eq!(tree.get(key), model.get(&key));
    }
    assert_eq!(*tree, from_model(model), "tree shape depends on edit history");
}

fn boundary_keys() -> impl DoubleEndedIterator<Item = u32> {
    [0, 1]
        .into_iter()
        .chain((1..8).flat_map(|digit| {
            let boundary = 1 << (4 * digit);
            [boundary - 1, boundary, boundary + 1]
        }))
        .chain([u32::MAX])
}

#[test]
fn edits_preserve_snapshots_as_the_root_grows_and_shrinks() {
    let mut tree = Tree::new();
    let mut model = Model::new();
    let mut snapshots = Vec::new();
    for key in boundary_keys() {
        snapshots.push((tree.clone(), model.clone()));
        for value in [1, 2] {
            assert_eq!(tree.insert(key, value), model.insert(key, value));
            assert_matches(&tree, &model);
        }
    }
    for key in boundary_keys().rev() {
        snapshots.push((tree.clone(), model.clone()));
        *tree.get_mut(key).unwrap() += 1;
        *model.get_mut(&key).unwrap() += 1;
        assert_matches(&tree, &model);
        assert_eq!(tree.remove(key), model.remove(&key));
        assert_matches(&tree, &model);
        assert_eq!(tree.remove(key), None);
        assert_eq!(tree.get_mut(key), None);
    }
    for (snapshot, expected) in snapshots {
        assert_matches(&snapshot, &expected);
    }
}

#[test]
fn joins_match_ordered_maps_for_unique_and_shared_roots() {
    // Start with a common root. Vary height, overlap, and whether an
    // overlapping value contributes any new bits to the union.
    let base_model = Model::from([(0, 1)]);
    let base = from_model(&base_model);
    let mut cases = vec![(Tree::new(), Model::new()), (base.clone(), base_model.clone())];
    for key in boundary_keys() {
        for value in [1, 3] {
            let mut tree = base.clone();
            let mut model = base_model.clone();
            tree.insert(key, value);
            model.insert(key, value);
            cases.push((tree, model));
        }
        let singleton = Model::from([(key, 2)]);
        cases.push((from_model(&singleton), singleton));
    }

    let full: Model = boundary_keys().map(|k| (k, 1)).collect();
    let full_tree = from_model(&full);
    for (key, value) in [(15, 2), (1 << 28, 3), (u32::MAX, 1)] {
        let mut tree = full_tree.clone();
        let mut model = full.clone();
        tree.insert(key, value);
        model.insert(key, value);
        cases.push((tree, model));
    }

    for (left, before) in &cases {
        for (right, other) in &cases {
            assert_eq!(left == right, before == other);
            let mut harvested: BTreeSet<_> = other.iter().map(|(&k, &v)| (k, v)).collect();
            let mut full = harvested.clone();
            full.extend(before.iter().map(|(&k, &v)| (k, v)));
            left.for_each_unshared(Some(right), |k, &v| {
                harvested.insert((k, v));
            });
            assert_eq!(harvested, full);

            let mut union = before.clone();
            for (&key, value) in other {
                *union.entry(key).or_default() |= value;
            }
            let mut intersection = before.clone();
            intersection.retain(|key, value| other.get(key) == Some(value));

            for shared in [false, true] {
                let destination = || if shared { left.clone() } else { from_model(before) };
                let mut dst = destination();
                let changed = dst.merge_with(right, |a, b| a | b != *a, |a, b| *a |= b);
                assert_eq!(changed, union != *before);
                assert_matches(&dst, &union);

                let mut dst = destination();
                let changed = dst.merge_with_fn(right, |a, b| {
                    let old = *a;
                    *a |= b;
                    *a != old
                });
                assert_eq!(changed, union != *before);
                assert_matches(&dst, &union);

                let mut dst = destination();
                assert_eq!(dst.intersect_eq(right), intersection != *before);
                assert_matches(&dst, &intersection);
            }
            assert_matches(left, before);
            assert_matches(right, other);
        }
    }
}
