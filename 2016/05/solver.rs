use aoc::prelude::*;
use std::fmt::Write;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread;

#[derive(Debug)]
struct State {
    prefix: String,
    index: AtomicUsize,
    done: AtomicBool,
}

impl State {
    fn new(prefix: String) -> Self {
        Self {
            prefix,
            index: AtomicUsize::new(0),
            done: AtomicBool::new(false),
        }
    }
}

#[derive(Debug, Default)]
struct Password {
    data: Vec<(usize, u8)>,
    filled: Vec<u8>,
    result: [u8; 8],
}

impl Password {
    fn done(&self) -> bool {
        self.filled.len() == self.result.len()
    }

    fn add(&mut self, i: usize, c1: u8, c2: u8) {
        self.data.push((i, c1));
        if (c1 as usize) < self.result.len() && !self.filled.contains(&c1) {
            self.filled.push(c1);
            self.result[c1 as usize] = c2;
        }
    }

    fn part1(&self) -> Vec<u8> {
        self.data
            .iter()
            .sorted()
            .take(self.result.len())
            .map(|(_, ch)| *ch)
            .collect()
    }

    fn part2(&self) -> Vec<u8> {
        self.result.to_vec()
    }
}

fn main() {
    answer::timer(solution);
}

fn solution() {
    let prefix = Reader::default().parse();
    let password = get_password(prefix);
    answer::part1("d4cd2ee1", &to_hex(&password.part1()));
    answer::part2("f2c730e5", &to_hex(&password.part2()));
}

fn get_password(prefix: String) -> Password {
    let state = State::new(prefix);
    let password = Mutex::new(Password::default());
    thread::scope(|scope| {
        let threads = thread::available_parallelism().unwrap().get();
        for _ in 0..threads {
            scope.spawn(|| worker(&state, &password, 1_000));
        }
    });
    password.into_inner().unwrap()
}

fn worker(state: &State, mutex: &Mutex<Password>, batch_size: usize) {
    let mut inputs = vec![state.prefix.clone(); batch_size];
    while !state.done.load(Ordering::Relaxed) {
        let start = state.index.fetch_add(batch_size, Ordering::Relaxed);
        let inputs = inputs.iter_mut().enumerate().map(|(i, input)| {
            input.truncate(state.prefix.len());
            write!(input, "{}", start + i).unwrap();
            input.as_str()
        });
        for (i, digest) in Md5::hash(inputs).enumerate() {
            let word = digest[0];
            // First 5 hex characters == "00000"
            if word & 0xfffff000 == 0 {
                // Retrieve characters 6 & 7
                let c1 = ((word & 0xf00) >> 8) as u8;
                let c2 = ((word & 0x0f0) >> 4) as u8;
                let mut password = mutex.lock().unwrap();
                password.add(start + i, c1, c2);
                if password.done() {
                    state.done.store(true, Ordering::Relaxed);
                }
            }
        }
    }
}

fn to_hex(chars: &[u8]) -> String {
    chars.iter().map(|ch| format!("{:x}", ch)).join("")
}
