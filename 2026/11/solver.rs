use aoc::prelude::*;

#[derive(Debug, Clone)]
struct Range {
    lower: i64,
    upper: i64,
    count: i64,
}

impl Range {
    fn merge(ranges: impl Iterator<Item = Self>) -> Vec<Self> {
        let mut events: HashMap<i64, i64> = HashMap::default();
        for range in ranges {
            *events.entry(range.lower).or_default() += range.count;
            *events.entry(range.upper + 1).or_default() -= range.count;
        }
        let positions: Vec<_> = events
            .keys()
            .copied()
            .filter(|position| events[position] != 0)
            .sorted()
            .collect();
        let mut ranges = Vec::default();
        let mut count = 0;
        for &[lower, next] in positions.array_windows() {
            count += events[&lower];
            if count > 0 {
                ranges.push(Self {
                    lower,
                    upper: next - 1,
                    count,
                });
            }
        }
        ranges
    }

    fn valid(&self) -> bool {
        self.lower <= self.upper
    }

    fn contains(&self, value: i64) -> bool {
        self.lower <= value && value <= self.upper
    }
}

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
    fn magnitude(&self) -> i64 {
        match self {
            Self::Add(n) | Self::Subtract(n) => n.abs(),
        }
    }

    fn apply(&self, value: i64) -> i64 {
        match self {
            Self::Add(n) => value + n,
            Self::Subtract(n) => n - value,
        }
    }

    fn apply_range(&self, range: &Range) -> Range {
        let a = self.apply(range.lower);
        let b = self.apply(range.upper);
        Range {
            lower: a.min(b),
            upper: a.max(b),
            count: range.count,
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

    fn split(&self, range: &Range) -> (Range, Range) {
        let mut matching = range.clone();
        let mut remaining = range.clone();
        match self {
            Self::Less(n) => {
                matching.upper = matching.upper.min(n - 1);
                remaining.lower = remaining.lower.max(*n);
            }
            Self::Greater(n) => {
                matching.lower = matching.lower.max(n + 1);
                remaining.upper = remaining.upper.min(*n);
            }
        }
        (matching, remaining)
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

    fn apply_range(&self, range: &Range) -> Vec<Range> {
        let Some(condition) = &self.condition else {
            return vec![self.operation.apply_range(range)];
        };
        let (matching, remaining) = condition.split(range);
        let mut result = Vec::default();
        if matching.valid() {
            result.push(self.operation.apply_range(&matching));
        }
        if remaining.valid() {
            result.push(remaining);
        }
        result
    }
}

fn main() {
    answer::timer(solution);
}

fn solution() {
    let target = 2026;
    let instructions = Reader::default().lines::<Instruction>();

    let mut accumulator = target;
    for instruction in &instructions {
        accumulator = instruction.apply(accumulator);
    }
    answer::part1(13059428, accumulator);

    let mut bound = target.abs();
    for instruction in &instructions {
        bound += instruction.operation.magnitude();
    }
    let mut ranges = vec![Range {
        lower: -bound,
        upper: bound,
        count: 1,
    }];
    for instruction in &instructions {
        let next = ranges
            .iter()
            .flat_map(|range| instruction.apply_range(range));
        ranges = Range::merge(next);
    }
    let result = ranges
        .iter()
        .filter(|range| range.contains(target))
        .map(|range| range.count)
        .sum();
    answer::part2(142216182003510, result);
}
