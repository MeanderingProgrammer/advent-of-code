use crate::prelude::*;
use std::collections::VecDeque;
use std::hash::Hash;
use std::ops::Add;

pub trait Neighbors {
    type T: Clone + Hash + Eq;

    fn neighbors(&self, node: &Self::T) -> impl Iterator<Item = Self::T>;
}

pub fn bfs<G: Neighbors>(graph: &G, start: G::T) -> impl Iterator<Item = (G::T, usize)> {
    search(graph, start, true)
}

pub fn dfs<G: Neighbors>(graph: &G, start: G::T) -> impl Iterator<Item = (G::T, usize)> {
    search(graph, start, false)
}

fn search<G: Neighbors>(
    graph: &G,
    start: G::T,
    front: bool,
) -> impl Iterator<Item = (G::T, usize)> {
    let mut queue = VecDeque::from([(start, 0)]);
    let mut seen = HashSet::default();
    std::iter::from_fn(move || {
        // remove from either the front (BFS) or back (DFS)
        while let Some((node, weight)) = if front {
            queue.pop_front()
        } else {
            queue.pop_back()
        } {
            if seen.contains(&node) {
                continue;
            }
            seen.insert(node.clone());
            graph
                .neighbors(&node)
                .filter(|adjacent| !seen.contains(adjacent))
                .for_each(|adjacent| queue.push_back((adjacent, weight + 1)));
            return Some((node, weight));
        }
        None
    })
}

pub trait WeightedNeighbors {
    type T: Clone + Hash + Eq;
    type W: Clone + Default + Ord + Copy + Add<Output = Self::W>;

    fn neighbors(&self, node: &Self::T) -> impl Iterator<Item = (Self::T, Self::W)>;
}

pub fn dijkstra<G: WeightedNeighbors>(
    graph: &G,
    start: G::T,
) -> impl Iterator<Item = (G::T, G::W)> {
    let mut queue = PriorityQueue::new(HeapKind::Min);
    queue.push(start, G::W::default());
    let mut seen = HashSet::default();
    std::iter::from_fn(move || {
        while let Some((node, weight)) = queue.pop() {
            if seen.contains(&node) {
                continue;
            }
            seen.insert(node.clone());
            graph
                .neighbors(&node)
                .filter(|(adjacent, _)| !seen.contains(adjacent))
                .for_each(|(adjacent, cost)| queue.push(adjacent, weight + cost));
            return Some((node, weight));
        }
        None
    })
}
