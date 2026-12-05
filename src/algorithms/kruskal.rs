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

#[derive(Clone, Copy)]
struct Edge {
    u: usize,
    v: usize,
    w: i64,
}

fn kruskal(edges: &[Edge]) -> Vec<Edge> {
    todo!()
}