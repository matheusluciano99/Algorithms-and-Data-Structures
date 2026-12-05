use std::collections::HashMap;

#[derive(Default)]
struct DisjointSets {
    parent: HashMap<usize, usize>,
    rank: HashMap<usize, usize>,
}

impl DisjointSets {
    fn new() -> Self {
        Self::default()
    }

    fn make_set(&mut self, vertex: usize) {
        self.parent.entry(vertex).or_insert(vertex);
        self.rank.entry(vertex).or_insert(0);
    }

    fn find_set(&mut self, vertex: usize) -> usize {
        let parent = self.parent[&vertex];

        if parent == vertex {
            return vertex;
        }

        let root = self.find_set(parent);
        self.parent.insert(vertex, root);
        root
    }

    fn union(&mut self, a: usize, b: usize) {
        let root_a = self.find_set(a);
        let root_b = self.find_set(b);

        if root_a == root_b {
            return;
        }

        let rank_a = self.rank[&root_a];
        let rank_b = self.rank[&root_b];

        if rank_a > rank_b {
            self.parent.insert(root_b, root_a);
        } else {
            self.parent.insert(root_a, root_b);

            if rank_a == rank_b {
                self.rank.insert(root_b, rank_b + 1);
            }
        }
    }

    fn num_sets(&self) -> usize {
        self.parent
            .iter()
            .filter(|(vertex, parent)| vertex == parent)
            .count()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Eq, Ord)]
struct Edge {
    u: usize,
    v: usize,
    w: i64,
}

fn kruskal(edges: &[Edge]) -> Vec<Edge> {
    
    let mut ds = DisjointSets::new();

    for edge in edges {
        ds.make_set(edge.u);
        ds.make_set(edge.v);
    }

    let mut w_sorted = edges.to_vec();
    w_sorted.sort_by_key(|edge| edge.w);

    let mut result = Vec::new();

    for edge in w_sorted {
        let rep_u = ds.find_set(edge.u);
        let rep_v = ds.find_set(edge.v);

        if rep_u != rep_v {
            result.push(edge);
            ds.union(edge.u, edge.v);
        }
    }

    result

}

#[test]
fn test_kruskal_skips_cycles_to_connect_all_vertices() {
    let ab = Edge { u: 0, v: 1, w: 1 };
    let bc = Edge { u: 1, v: 2, w: 2 };
    let cd = Edge { u: 2, v: 3, w: 4 };
    let edges = [
        Edge { u: 0, v: 3, w: 9 },
        cd,
        Edge { u: 0, v: 2, w: 3 },
        bc,
        ab,
    ];

    let mut tree = kruskal(&edges);
    tree.sort_unstable();
    assert_eq!(tree, [ab, bc, cd]);
}

#[test]
fn test_kruskal_returns_a_forest_for_disconnected_components() {
    let ab = Edge { u: 10, v: 20, w: -2 };
    let cd = Edge { u: 30, v: 40, w: 3 };
    let edges = [
        Edge { u: 10, v: 20, w: 7 },
        cd,
        Edge { u: 10, v: 10, w: -5 },
        ab,
    ];

    let mut forest = kruskal(&edges);
    forest.sort_unstable();
    assert_eq!(forest, [ab, cd]);
}

#[test]
fn test_kruskal_allows_any_minimum_tree_when_weights_tie() {
    let triangle = [
        Edge { u: 0, v: 1, w: 1 },
        Edge { u: 1, v: 2, w: 1 },
        Edge { u: 0, v: 2, w: 1 },
    ];

    let tree = kruskal(&triangle);
    assert_eq!(tree.len(), 2);
    assert_ne!(tree[0], tree[1]);
    assert!(tree.iter().all(|edge| triangle.contains(edge)));
}

#[test]
fn test_kruskal_empty_graph() {
    assert!(kruskal(&[]).is_empty());
}
