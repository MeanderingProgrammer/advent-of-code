use aoc::prelude::*;
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Illegible,
}

impl FromChar for Color {
    fn from_char(ch: char) -> Option<Self> {
        match ch {
            'r' => Some(Self::Red),
            'o' => Some(Self::Orange),
            'y' => Some(Self::Yellow),
            'g' => Some(Self::Green),
            'b' => Some(Self::Blue),
            'v' => Some(Self::Violet),
            '?' => Some(Self::Illegible),
            _ => None,
        }
    }
}

#[derive(Debug)]
struct Barcode {
    values: Vec<Color>,
}

impl FromStr for Barcode {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let values = s.chars().flat_map(Color::from_char).collect();
        Ok(Self { values })
    }
}

impl Barcode {
    fn instructions(&self) -> usize {
        (1..=self.values.len()).find(|&i| self.valid(i)).unwrap()
    }

    fn valid(&self, n: usize) -> bool {
        let mut pattern: Vec<_> = self.values.iter().take(n).cloned().collect();
        for (i, value) in self.values.iter().enumerate().skip(n) {
            let target = &pattern[i % n];
            if value == target || value == &Color::Illegible {
                continue;
            } else if target == &Color::Illegible {
                pattern[i % n] = value.clone();
            } else {
                return false;
            }
        }
        true
    }
}

fn main() {
    answer::timer(solution);
}

fn solution() {
    let barcodes = Reader::default().lines::<Barcode>();

    let part1 = barcodes.iter().map(|barcode| barcode.instructions()).sum();
    answer::part1(7973, part1);

    let full_barcode = Barcode {
        values: barcodes
            .into_iter()
            .flat_map(|barcode| barcode.values)
            .collect(),
    };
    let part2 = full_barcode.instructions();
    answer::part2(1919, part2);
}
