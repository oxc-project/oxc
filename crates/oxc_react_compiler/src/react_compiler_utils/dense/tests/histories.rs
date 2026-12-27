//! Check interleaved operations on several versions of the same map.

use super::{Model, Tree, assert_entries, assert_matches, boundary_keys};

fn run_history(seed: u32, steps: usize) {
    // Fixed xorshift32 sequence so a failing history replays on any platform.
    let mut state = seed;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state
    };
    let boundaries: Vec<_> = boundary_keys().collect();
    let mut versions: Vec<(Tree, Model)> = vec![(Tree::default(), Model::new()); 8];
    for step in 0..steps {
        let dst = next() as usize % versions.len();
        let src = (dst + 1 + next() as usize % (versions.len() - 1)) % versions.len();
        let [(tree, model), (other, rhs)] = versions.get_disjoint_mut([dst, src]).unwrap();

        let bits = next();
        let key = match next() % 5 {
            0 if !model.is_empty() => *model.keys().nth(bits as usize % model.len()).unwrap(),
            1 => bits & 0xff,
            2 => 0x1234_5600 | (bits & 0xff),
            3 => boundaries[bits as usize % boundaries.len()],
            _ => bits,
        };
        let value = next() as u8;
        match next() % 12 {
            0..=3 => assert_eq!(tree.insert(key, value), model.insert(key, value)),
            4 => assert_eq!(tree.remove(key), model.remove(&key)),
            5 => assert_eq!(
                tree.get_mut(key).map(|v| std::mem::replace(v, value)),
                model.get_mut(&key).map(|v| std::mem::replace(v, value)),
            ),
            6 | 7 => {
                *tree = other.clone();
                *model = rhs.clone();
            }
            op @ (8 | 9) => {
                // Right-biased union exposes reversed callback operands.
                let mut expected = model.clone();
                expected.extend(rhs.iter().map(|(&k, &v)| (k, v)));
                let changed = if op == 8 {
                    tree.merge_with(other, |a, b| a != b, |a, b| *a = *b)
                } else {
                    tree.merge_with_fn(other, |a, b| std::mem::replace(a, *b) != *b)
                };
                assert_eq!(changed, expected != *model, "seed {seed}, step {step}");
                *model = expected;
            }
            10 => {
                let len = model.len();
                model.retain(|k, v| rhs.get(k) == Some(v));
                assert_eq!(tree.intersect_eq(other), model.len() != len);
            }
            _ => {
                *tree = Tree::new();
                model.clear();
            }
        }
        assert_eq!(tree.get(key), model.get(&key));
        assert_eq!(tree == other, model == rhs);
        assert_matches(tree, model);
        for (snapshot, expected) in &versions {
            assert_entries(snapshot, expected);
        }
    }
}

#[test]
fn branching_edit_histories_match_ordered_maps() {
    for seed in 1..=16 {
        eprintln!("history seed {seed}");
        run_history(seed, 512);
    }
}
