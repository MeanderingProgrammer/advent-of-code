use aoc::prelude::*;
use std::str::FromStr;

#[derive(Debug)]
enum Instruction {
    Location(String, Point),
    Between(String, String, String),
    Offset(String, Point, String),
}

impl FromStr for Instruction {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (name, instruction) = s.split_once(" is ").unwrap();
        let (prefix, suffix) = instruction.split_once(" ").unwrap();
        let result = match prefix {
            "at" => Self::Location(name.into(), suffix.parse()?),
            "between" => {
                let (left, right) = suffix.split_once(" and ").unwrap();
                Self::Between(name.into(), left.into(), right.into())
            }
            _ => {
                let from = suffix.strip_prefix("from ").unwrap();
                Self::Offset(name.into(), prefix.parse()?, from.into())
            }
        };
        Ok(result)
    }
}

impl Instruction {
    fn names(&self) -> Vec<&String> {
        match self {
            Self::Location(name, _) => vec![name],
            Self::Between(name, left, right) => vec![name, left, right],
            Self::Offset(name, _, from) => vec![name, from],
        }
    }

    fn equation(&self, ids: &Ids<String>) -> Vec<f64> {
        let n = ids.len();
        let mut row = vec![0.0; n + 2];
        match self {
            Self::Location(name, point) => {
                row[ids.get(name)] += 1.0;
                row[n] = point.x as f64;
                row[n + 1] = point.y as f64;
            }
            Self::Between(name, left, right) => {
                row[ids.get(name)] += 2.0;
                row[ids.get(left)] -= 1.0;
                row[ids.get(right)] -= 1.0;
            }
            Self::Offset(name, offset, from) => {
                row[ids.get(name)] += 1.0;
                row[ids.get(from)] -= 1.0;
                row[n] = offset.x as f64;
                row[n + 1] = offset.y as f64;
            }
        }
        row
    }
}

fn main() {
    answer::timer(solution);
}

fn solution() {
    let instructions = Reader::default().lines::<Instruction>();
    let resolved = resolve(&instructions);
    answer::part1(Point::new(11864, 12266), resolved["SHOVEL"].clone());
    answer::part2(Point::new(12868, 12000), resolved["X"].clone());
}

fn resolve(instructions: &[Instruction]) -> HashMap<String, Point> {
    let mut ids: Ids<String> = Ids::default();
    for name in instructions.iter().flat_map(Instruction::names) {
        ids.set(name);
    }

    let mut matrix: Matrix = instructions
        .iter()
        .map(|instruction| instruction.equation(&ids))
        .collect();
    let n = ids.len();

    matrix.rref(n);

    let mut resolved = HashMap::default();
    for row in matrix.iter() {
        let i = (0..n).find(|&i| row[i].abs() > Matrix::EPSILON).unwrap();
        let x = row[n].round() as i32;
        let y = row[n + 1].round() as i32;
        resolved.insert(ids.from(i), Point::new(x, y));
    }
    resolved
}
