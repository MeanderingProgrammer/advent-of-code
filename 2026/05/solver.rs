use aoc::prelude::*;

#[derive(Debug)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(u8, u8),
    Octal,
    Remove,
}

impl FromStr for Button {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let value = s
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .unwrap();

        let result = match value {
            "oct" => Self::Octal,
            "bksp" => Self::Remove,
            s if s.starts_with("*") => Self::Multiply(s[1..].parse().unwrap()),
            s if s.starts_with("/") => Self::Divide(s[1..].parse().unwrap()),
            s if s.contains("->") => {
                let (from, to) = s.split_once("->").unwrap();
                Self::Replace(from.parse().unwrap(), to.parse().unwrap())
            }
            s => Self::Append(s.parse().unwrap()),
        };

        Ok(result)
    }
}

impl Button {
    fn press(&self, value: usize) -> usize {
        let result = match self {
            Self::Append(n) => (value * 10) + n,
            Self::Multiply(n) => value * n,
            Self::Divide(n) => value / n,
            Self::Replace(from, to) => value
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse()
                .unwrap(),
            Self::Octal => format!("{:o}", value).parse().unwrap(),
            Self::Remove => value / 10,
        };
        if result < 10000 { result } else { value }
    }
}

#[derive(Debug)]
struct Microwave {
    buttons: Vec<Button>,
}

impl Neighbors for Microwave {
    type T = usize;

    fn neighbors(&self, node: &Self::T) -> impl Iterator<Item = Self::T> {
        self.buttons.iter().map(|button| button.press(*node))
    }
}

fn main() {
    answer::timer(solution);
}

fn solution() {
    let line = Reader::default().line::<String>();
    let buttons = line.split(" ").map(|s| s.parse().unwrap()).collect();

    let mut part1 = 0;
    let mut part2 = 0;
    let microwave = Microwave { buttons };
    for (value, n) in search::bfs(&microwave, 0) {
        if n <= 3 {
            part1 += value;
        }
        part2 += value;
    }

    answer::part1(21813, part1);
    answer::part2(41811222, part2);
}
