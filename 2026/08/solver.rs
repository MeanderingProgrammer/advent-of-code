use aoc::prelude::*;
use std::str::FromStr;

#[derive(Debug)]
struct Password {
    seed: Vec<char>,
}

impl FromStr for Password {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let seed: String = Str::nth(s, ' ', 1);
        let seed = seed.chars().collect();
        Ok(Self { seed })
    }
}

impl Password {
    fn get(&self, start: usize, length: usize) -> String {
        (start..start + length).map(|i| self.get_char(i)).collect()
    }

    fn get_char(&self, mut n: usize) -> char {
        while n > self.seed.len() {
            n -= self.seed.len();
            let size = (2.0 * n as f64).sqrt().round() as usize;
            let end = size * (size + 1) / 2;
            n = end - n + size;
        }
        self.seed[n - 1]
    }
}

fn main() {
    answer::timer(solution);
}

fn solution() {
    let lines = Reader::default().lines::<String>();

    let password: Password = lines[0].parse().unwrap();
    let start: usize = Str::nth(&lines[1], ' ', 2);
    let length: usize = Str::nth(&lines[2], ' ', 2);
    let offset: usize = 100000000000000;

    answer::part1("wsqgsvgdwsvmtdws", &password.get(start, length));
    answer::part2("qgmtddgvmtdwsqgm", &password.get(start + offset, length));
}
