use std::cmp::{Reverse, max};
use std::collections::BinaryHeap;


#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Eq, Ord)]
struct Edge {
    u: usize,
    v: usize,
    w: i64,
}

fn prim(edges: &[Edge]) -> Vec<Edge> {

    let adj_len = edges
        .iter()
        .map(|edge| max(edge.u, edge.v))
        .max()
        .map_or(0, |max_id| max_id + 1);

    let mut adj: Vec<Vec<Edge>> = vec![Vec::new(); adj_len];

    for edge in edges {
        adj[edge.u].push(*edge);
        adj[edge.v].push(*edge);
    }

    if adj.len() == 0 {
        return vec![];
    }

    let mut visited: Vec<bool> = vec![false; adj_len];
    visited[0] = true;

    let mut heap: BinaryHeap<Reverse<(i64, usize, usize)>> = BinaryHeap::new();

    for edge in &adj[0]{
        let to_edge = if edge.u == 0 { edge.v} else {edge.u};
        heap.push(Reverse((edge.w, 0, to_edge)));
    }
    
    let mut result = Vec::new();
    
    while heap.len() != 0 {
        if let Some(Reverse((weight, from, to))) = heap.pop() {
            if !visited[to] {
                visited[to] = true;
                result.push(Edge { u: from, v: to, w: weight });

                for edge in &adj[to] {
                    let neighbor = if edge.u == to { edge.v } else { edge.u };
                    heap.push(Reverse((edge.w, to, neighbor)));
                }
            }
        }
    }
    result

}

#[test]
fn test_prim_finds_minimum_spanning_tree() {
    let edges = [
        Edge { u: 0, v: 2, w: 8 },
        Edge { u: 1, v: 0, w: 6 },
        Edge { u: 1, v: 1, w: -5 },
        Edge { u: 1, v: 0, w: 2 },
        Edge { u: 2, v: 1, w: -1 },
    ];
    let expected = [Edge { u: 0, v: 1, w: 2 }, Edge { u: 1, v: 2, w: -1 }];

    let mut tree = prim(&edges);
    tree.sort_unstable();
    assert_eq!(tree, expected);
}

#[test]
fn test_prim_allows_any_minimum_tree_when_weights_tie() {
    let triangle = [
        Edge { u: 0, v: 1, w: 1 },
        Edge { u: 0, v: 2, w: 1 },
        Edge { u: 1, v: 2, w: 1 },
    ];

    let mut tree = prim(&triangle);
    for edge in &mut tree {
        if edge.u > edge.v {
            std::mem::swap(&mut edge.u, &mut edge.v);
        }
    }

    assert_eq!(tree.len(), 2);
    assert_ne!(tree[0], tree[1]);
    assert!(tree.iter().all(|edge| triangle.contains(edge)));
}

#[test]
fn test_prim_returns_only_the_component_containing_zero() {
    let connected = Edge { u: 0, v: 2, w: 3 };
    let disconnected = Edge { u: 1, v: 3, w: 1 };

    assert_eq!(prim(&[disconnected, connected]), [connected]);
    assert!(prim(&[disconnected]).is_empty());
}

#[test]
fn test_prim_empty_graph() {
    assert!(prim(&[]).is_empty());
}
