use std::cmp::Reverse;
use std::collections::BinaryHeap;


#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Eq, Ord)]
struct Edge {
    u: usize,
    v: usize,
    w: i64,
}

fn prim(edges: &[Edge]) -> Vec<Edge> {
    todo!("Implement Prim's algorithm")
}