use std::ptr;

use super::{CowRadixTree, Model, Tree, from_model};

#[test]
fn redundant_operations_keep_the_shared_root() {
    let model = Model::from([(0, 1), (15, 2), (16, 3), (u32::MAX, 4)]);
    let snapshot = from_model(&model);
    let mut tree = snapshot.clone();
    let root = snapshot.root.as_deref().unwrap();
    let still_shared = |tree: &Tree| assert!(ptr::eq(root, tree.root.as_deref().unwrap()));

    still_shared(&tree);
    for missing in [1, 128] {
        assert!(tree.get_mut(missing).is_none());
        still_shared(&tree);
        assert!(tree.remove(missing).is_none());
        still_shared(&tree);
    }

    // Even when equality requires inspecting every entry, nothing should detach.
    let rebuilt = from_model(&model);
    for rhs in [&snapshot, &rebuilt] {
        assert!(!tree.merge_with(rhs, |a, b| a != b, |_, _| unreachable!()));
        still_shared(&tree);
        assert!(!tree.merge_with_fn(rhs, |a, b| std::mem::replace(a, *b) != *b));
        still_shared(&tree);
        assert!(!tree.intersect_eq(rhs));
        still_shared(&tree);
    }
}

#[test]
fn nested_snapshots_detach_only_the_edited_path() {
    let inner = from_model(&Model::from([(15, 1), (16, 2)]));
    let mut snapshot = CowRadixTree::new();
    snapshot.insert(0, inner.clone());
    snapshot.insert(u32::MAX, inner);
    let mut branch = snapshot.clone();

    *branch.get_mut(0).unwrap().get_mut(15).unwrap() = 3;

    let (old, new) = (snapshot.get(0).unwrap(), branch.get(0).unwrap());
    assert_eq!(old.get(15), Some(&1));
    assert_eq!(new.get(15), Some(&3));
    assert!(ptr::eq(old.get(16).unwrap(), new.get(16).unwrap()));
    assert!(ptr::eq(snapshot.get(u32::MAX).unwrap(), branch.get(u32::MAX).unwrap()));
}

#[test]
fn disjoint_merges_share_values_without_cloning_them() {
    struct NoCopy(u32);
    impl Clone for NoCopy {
        fn clone(&self) -> Self {
            panic!("cloned a value in a disjoint subtree");
        }
    }

    let mut low = CowRadixTree::new();
    low.insert(0, NoCopy(10));
    let mut high = CowRadixTree::new();
    high.insert(u32::MAX, NoCopy(20));

    for (left, right) in [(&low, &high), (&high, &low)] {
        let mut a = left.clone();
        let mut b = left.clone();
        assert!(a.merge_with(right, |_, _| unreachable!(), |_, _| unreachable!()));
        assert!(b.merge_with_fn(right, |_, _| unreachable!()));
        for tree in [a, b] {
            for (k, source) in [(0, &low), (u32::MAX, &high)] {
                assert!(ptr::eq(tree.get(k).unwrap(), source.get(k).unwrap()));
                assert_eq!(tree.get(k).unwrap().0, source.get(k).unwrap().0);
            }
        }
    }
}

#[test]
fn operations_on_identical_snapshots_do_not_inspect_values() {
    #[derive(Clone)]
    struct Opaque;
    impl PartialEq for Opaque {
        fn eq(&self, _: &Self) -> bool {
            panic!("compared values in a shared subtree");
        }
    }

    let mut tree = CowRadixTree::new();
    tree.insert(u32::MAX, Opaque);
    let rhs = tree.clone();
    assert!(tree == rhs);
    assert!(!tree.merge_with(&rhs, |_, _| unreachable!(), |_, _| unreachable!()));
    assert!(!tree.merge_with_fn(&rhs, |_, _| unreachable!()));
    assert!(!tree.intersect_eq(&rhs));
    tree.for_each_unshared(Some(&rhs), |_, _| panic!("visited a shared entry"));
}

#[test]
fn harvesting_a_single_edit_visits_only_its_leaf() {
    let model: Model = (0..4096).map(|i| (i, 0)).collect();
    let mut tree = from_model(&model);
    for key in (0..4096).step_by(17) {
        let previous = tree.clone();
        tree.insert(key, 1);
        let mut saw_edit = false;
        tree.for_each_unshared(Some(&previous), |k, &v| {
            assert_eq!(k >> 4, key >> 4);
            saw_edit |= k == key && v == 1;
        });
        assert!(saw_edit);
    }
}

#[test]
fn nested_joins_do_not_revisit_facts_from_either_arm() {
    const JOINS: u8 = 32;
    for width in [100, 10_000] {
        for wide_arm_first in [false, true] {
            let narrow = from_model(&Model::from([(0, 0)]));
            let mut inner = narrow.clone();
            for key in 0..width {
                inner.insert(0x10000 + key, 1);
            }

            let mut visits = 0;
            let mut edits = Vec::new();
            for depth in 1..=JOINS {
                let arms = if wide_arm_first { [&inner, &narrow] } else { [&narrow, &inner] };
                let mut join = arms[0].clone();
                join.merge_with_fn(arms[1], |_, _| false);
                // Each enclosing join contributes one new fact on its own leaf.
                join.insert(16 * u32::from(depth), depth);
                join.for_each_unshared(arms, |key, &value| {
                    visits += 1;
                    if key == 16 * u32::from(depth) {
                        edits.push(value);
                    }
                });
                inner = join;
            }
            assert_eq!(
                visits,
                usize::from(JOINS),
                "width={width}, wide_arm_first={wide_arm_first}"
            );
            assert_eq!(edits, (1..=JOINS).collect::<Vec<_>>());
        }
    }
}

#[test]
fn wide_join_harvests_only_the_edited_leaf() {
    let base = from_model(&Model::from([(15, 0)]));
    let mut arms = vec![Tree::new(), base.clone()];
    for shift in (4..32).step_by(4) {
        let mut arm = base.clone();
        arm.insert(1 << shift, 1);
        arms.push(arm);
    }
    arms.extend_from_within(..);
    let mut join = Tree::new();
    for arm in &arms {
        join.merge_with_fn(arm, |_, _| false);
    }
    // The arms containing the highest key are taller than the result after removal.
    join.remove(1 << 28);
    join.insert(15, 2);
    let mut visited = Vec::new();
    join.for_each_unshared(&arms, |k, &v| visited.push((k, v)));
    assert_eq!(visited, [(15, 2)]);
}
