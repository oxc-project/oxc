use std::sync::{Arc, atomic::AtomicBool};

/// One run's strongly connected components of the import graph. Labels from different runs never
/// match, and clearing `valid` disables every label of this run, e.g. if a labeled record is
/// relinked.
#[derive(Debug)]
pub struct ImportGraphRun {
    pub valid: AtomicBool,
}

impl Default for ImportGraphRun {
    fn default() -> Self {
        Self { valid: AtomicBool::new(true) }
    }
}

/// Component labels shared by every record in one linked module group, indexed by each file's
/// position in the group. Component IDs are local to the group.
#[derive(Debug)]
pub struct ImportGraphGroup {
    pub run: Arc<ImportGraphRun>,
    pub components: Vec<(usize, bool)>,
    /// Only needed if type-only requests occur within a cyclic component.
    pub cyclic_without_types: Option<Box<[bool]>>,
}

/// Returns `(component_id, is_cyclic)` for each node, in input order.
///
/// Iterative Tarjan avoids building the reverse graph or recursing on deep dependency chains.
/// Identifiers are node indices, so they are smaller than `edges.len()`.
pub fn cyclic_components(edges: &[Vec<usize>]) -> Vec<(usize, bool)> {
    struct Frame {
        node: usize,
        next_edge: usize,
        low: usize,
    }

    // A node is unseen until it gets an index, then active until assigned a component.
    // Only active nodes' indices are compared, so their stack positions suffice.
    let mut indices = vec![usize::MAX; edges.len()];
    let mut components = vec![(usize::MAX, false); edges.len()];
    let mut active = Vec::new();
    let mut dfs = Vec::new();
    for root in 0..edges.len() {
        if indices[root] != usize::MAX {
            continue;
        }
        indices[root] = active.len();
        dfs.push(Frame { node: root, next_edge: 0, low: active.len() });
        active.push(root);
        while let Some(frame) = dfs.last_mut() {
            if let Some(&dependency) = edges[frame.node].get(frame.next_edge) {
                frame.next_edge += 1;
                if indices[dependency] == usize::MAX {
                    indices[dependency] = active.len();
                    dfs.push(Frame { node: dependency, next_edge: 0, low: active.len() });
                    active.push(dependency);
                } else if components[dependency].0 == usize::MAX {
                    frame.low = frame.low.min(indices[dependency]);
                }
                continue;
            }

            let Frame { node, low, .. } = dfs.pop().unwrap();
            if low == indices[node] {
                // No edge from this subtree reaches an earlier active node.
                let cyclic = active.len() > low + 1 || edges[node].contains(&node);
                for member in active.drain(low..) {
                    components[member] = (node, cyclic);
                }
            } else if let Some(parent) = dfs.last_mut() {
                parent.low = parent.low.min(low);
            }
        }
    }
    components
}

#[cfg(test)]
mod tests {
    use super::cyclic_components;

    #[test]
    fn agrees_with_reachability_for_every_three_node_graph() {
        const N: usize = 3;
        assert_eq!(cyclic_components(&[]), []);
        for mask in 0..(1 << (N * N)) {
            let edges: Vec<Vec<usize>> = (0..N)
                .map(|node| (0..N).filter(|&dep| mask & (1 << (node * N + dep)) != 0).collect())
                .collect();
            let mut reachable = vec![vec![false; N]; N];
            for (node, dependencies) in edges.iter().enumerate() {
                for &dependency in dependencies {
                    reachable[node][dependency] = true;
                }
            }
            for pivot in 0..N {
                let via = reachable[pivot].clone();
                for row in &mut reachable {
                    if row[pivot] {
                        for (entry, &suffix) in row.iter_mut().zip(&via) {
                            *entry |= suffix;
                        }
                    }
                }
            }
            let components = cyclic_components(&edges);
            for (node, &(id, cyclic)) in components.iter().enumerate() {
                assert_eq!(cyclic, reachable[node][node], "graph {mask}, node {node}");
                for (other, &(other_id, _)) in components.iter().enumerate() {
                    assert_eq!(
                        id == other_id,
                        node == other || (reachable[node][other] && reachable[other][node]),
                        "graph {mask}, nodes {node} and {other}",
                    );
                }
            }
        }
    }

    #[test]
    fn deep_chain_leading_into_a_cycle_is_not_itself_cyclic() {
        let count = 50_000;
        let mut edges: Vec<_> = (1..count).map(|next| vec![next]).collect();
        edges.push(vec![count - 2]);
        let components = cyclic_components(&edges);
        assert!(components[..count - 2].iter().all(|&(_, cyclic)| !cyclic));
        assert!(components[count - 2].1);
        assert_eq!(components[count - 2], components[count - 1]);
    }
}
