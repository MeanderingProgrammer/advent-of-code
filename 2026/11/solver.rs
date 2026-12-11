use aoc::prelude::*;

#[derive(Debug)]
enum Operation {
    Add(i64),
    Subtract(i64),
}

impl FromStr for Operation {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some(value) = s.strip_prefix("acc + ") {
            Ok(Self::Add(value.parse().unwrap()))
        } else {
            let value = s.strip_suffix(" - acc").unwrap();
            Ok(Self::Subtract(value.parse().unwrap()))
        }
    }
}

impl Operation {
    fn apply(&self, value: i64) -> i64 {
        match self {
            Self::Add(n) => value + n,
            Self::Subtract(n) => n - value,
        }
    }
}

#[derive(Debug)]
enum Condition {
    Less(i64),
    Greater(i64),
}

impl FromStr for Condition {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some(value) = s.strip_prefix("< ") {
            Ok(Self::Less(value.parse().unwrap()))
        } else {
            let value = s.strip_prefix("> ").unwrap();
            Ok(Self::Greater(value.parse().unwrap()))
        }
    }
}

impl Condition {
    fn matches(&self, value: i64) -> bool {
        match self {
            Self::Less(n) => value < *n,
            Self::Greater(n) => value > *n,
        }
    }
}

#[derive(Debug)]
struct Instruction {
    operation: Operation,
    condition: Option<Condition>,
}

impl FromStr for Instruction {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.strip_prefix("acc = ").unwrap();
        match s.split_once(" if acc ") {
            Some((operation, condition)) => Ok(Self {
                operation: operation.parse()?,
                condition: Some(condition.parse()?),
            }),
            None => Ok(Self {
                operation: s.parse()?,
                condition: None,
            }),
        }
    }
}

impl Instruction {
    fn apply(&self, value: i64) -> i64 {
        if self
            .condition
            .as_ref()
            .is_none_or(|condition| condition.matches(value))
        {
            self.operation.apply(value)
        } else {
            value
        }
    }
}

#[derive(Debug)]
struct Computer {
    accumulator: i64,
}

impl Computer {
    fn apply(&mut self, instruction: &Instruction) {
        let result = instruction.apply(self.accumulator);
        self.accumulator = result;
    }
}

fn main() {
    answer::timer(solution);
}

fn solution() {
    let instructions = Reader::default().lines::<Instruction>();
    let mut computer = Computer { accumulator: 2026 };
    for instruction in &instructions {
        computer.apply(instruction);
    }
    answer::part1(13059428, computer.accumulator);
    answer::part2(1, 1);
}
