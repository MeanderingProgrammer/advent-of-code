use crate::prelude::*;
use std::collections::VecDeque;
use std::fmt::Debug;
use std::hash::Hash;
use std::ops::Add;

pub trait GraphSearch {
    type T: Debug + Clone + Hash + Eq;

    fn neighbors(&self, node: &Self::T) -> impl Iterator<Item = Self::T>;

    fn bfs(&self, start: Self::T) -> impl Iterator<Item = (Self::T, usize)> {
        self.run(start, true)
    }

    fn dfs(&self, start: Self::T) -> impl Iterator<Item = (Self::T, usize)> {
        self.run(start, false)
    }

    fn run(&self, start: Self::T, front: bool) -> impl Iterator<Item = (Self::T, usize)> {
        let mut queue = VecDeque::from([(start, 0)]);
        let mut seen = HashSet::default();
        std::iter::from_fn(move || {
            // Remove from either the front (BFS) or back (DFS)
            while let Some((node, weight)) = if front {
                queue.pop_front()
            } else {
                queue.pop_back()
            } {
                if seen.contains(&node) {
                    continue;
                }
                seen.insert(node.clone());

                for adjacent in self.neighbors(&node) {
                    if !seen.contains(&adjacent) {
                        queue.push_back((adjacent, weight + 1))
                    }
                }

                return Some((node, weight));
            }
            None
        })
    }
}

pub trait Dijkstra {
    type T: Debug + Clone + Hash + Eq;
    type W: Debug + Clone + Default + Ord + Copy + Add<Output = Self::W>;

    fn done(&self, node: &Self::T) -> bool;

    fn neighbors(&self, node: &Self::T) -> impl Iterator<Item = (Self::T, Self::W)>;

    fn run(&self, start: Self::T) -> Option<Self::W> {
        let mut queue = PriorityQueue::new(HeapKind::Min);
        queue.push(start, Self::W::default());
        let mut seen = HashSet::default();
        while let Some((node, weight)) = queue.pop() {
            if seen.contains(&node) {
                continue;
            }
            seen.insert(node.clone());

            if self.done(&node) {
                return Some(weight);
            }
            for (adjacent, cost) in self.neighbors(&node) {
                if !seen.contains(&adjacent) {
                    queue.push(adjacent, weight + cost);
                }
            }
        }
        None
    }
}
