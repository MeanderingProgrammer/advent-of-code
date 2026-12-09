use aoc::prelude::*;
use std::str::FromStr;

#[derive(Debug)]
struct Password {
    value: Vec<char>,
}

impl FromStr for Password {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let seed: String = Str::nth(s, ' ', 1);
        let value = seed.chars().collect();
        Ok(Self { value })
    }
}

impl Password {
    fn next(&mut self, n: usize) {
        for i in (n - 1..n - 1 + n).rev() {
            self.value.push(self.value[i]);
        }
    }

    fn get(&self, start: usize, length: usize) -> String {
        self.value[start - 1..start - 1 + length].iter().collect()
    }

    fn len(&self) -> usize {
        self.value.len()
    }
}

fn main() {
    answer::timer(solution);
}

fn solution() {
    let lines = Reader::default().lines::<String>();

    let mut password: Password = lines[0].parse().unwrap();
    let start: usize = Str::nth(&lines[1], ' ', 2);
    let length: usize = Str::nth(&lines[2], ' ', 2);

    let mut n = 1;
    while password.len() < (start + length) {
        password.next(n);
        n += 1;
    }

    answer::part1("wsqgsvgdwsvmtdws", &password.get(start, length));
    answer::part2(1, 1);
}
