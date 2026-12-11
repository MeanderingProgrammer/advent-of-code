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
    type W: Copy + Ord + Default + Add<Output = Self::W>;

    fn neighbors(&self, node: &Self::T) -> impl Iterator<Item = (Self::T, Self::W)>;

    fn heuristic(&self, _: &Self::T) -> Self::W {
        Self::W::default()
    }
}

pub fn dijkstra<G: WeightedNeighbors>(
    graph: &G,
    start: G::T,
) -> impl Iterator<Item = (G::T, G::W)> {
    let mut queue = PriorityQueue::new(HeapKind::Min);
    let priority = graph.heuristic(&start);
    queue.push(start, (priority, G::W::default()));
    let mut seen = HashSet::default();
    std::iter::from_fn(move || {
        while let Some((node, (_, weight))) = queue.pop() {
            if seen.contains(&node) {
                continue;
            }
            seen.insert(node.clone());
            graph
                .neighbors(&node)
                .filter(|(adjacent, _)| !seen.contains(adjacent))
                .for_each(|(adjacent, cost)| {
                    let weight = weight + cost;
                    let priority = weight + graph.heuristic(&adjacent);
                    queue.push(adjacent, (priority, weight));
                });
            return Some((node, weight));
        }
        None
    })
}
