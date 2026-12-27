use aoc::prelude::*;
use std::fmt::Write;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread;

#[derive(Debug)]
struct State {
    done: AtomicBool,
    index: AtomicUsize,
    result: AtomicUsize,
}

impl Default for State {
    fn default() -> Self {
        Self {
            done: AtomicBool::new(false),
            index: AtomicUsize::new(0),
            result: AtomicUsize::new(usize::MAX),
        }
    }
}

#[derive(Debug)]
struct Miner {
    prefix: String,
    mask: u32,
}

impl Miner {
    fn new(prefix: String, zeros: usize) -> Self {
        assert!(zeros <= 8);
        let mask = !((1 << (32 - (4 * zeros))) - 1);
        Self { prefix, mask }
    }

    fn matches(&self, start: usize, inputs: &mut [String]) -> Option<usize> {
        let inputs = inputs.iter_mut().enumerate().map(|(i, input)| {
            input.truncate(self.prefix.len());
            write!(input, "{}", start + i).unwrap();
            input.as_str()
        });
        Md5::hash(inputs)
            .position(|[digest, _, _, _]| digest & self.mask == 0)
            .map(|i| start + i)
    }
}

fn main() {
    answer::timer(solution);
}

fn solution() {
    let prefix = Reader::default().line::<String>();
    answer::part1(346386, first_index(prefix.clone(), 5));
    answer::part2(9958218, first_index(prefix.clone(), 6));
}

fn first_index(prefix: String, zeros: usize) -> usize {
    let state = State::default();
    let miner = Miner::new(prefix, zeros);
    thread::scope(|scope| {
        let threads = thread::available_parallelism().unwrap().get();
        for _ in 0..threads {
            scope.spawn(|| worker(&state, &miner, 1_000));
        }
    });
    state.result.load(Ordering::Relaxed)
}

fn worker(state: &State, miner: &Miner, batch_size: usize) {
    let mut inputs = vec![miner.prefix.clone(); batch_size];
    while !state.done.load(Ordering::Relaxed) {
        let start = state.index.fetch_add(batch_size, Ordering::Relaxed);
        if let Some(i) = miner.matches(start, &mut inputs) {
            state.done.store(true, Ordering::Relaxed);
            state.result.fetch_min(i, Ordering::Relaxed);
        }
    }
}
