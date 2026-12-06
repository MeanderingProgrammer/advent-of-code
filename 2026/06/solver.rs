use aoc::prelude::*;
use std::str::FromStr;

#[derive(Debug)]
struct Instruction {
    source: u16,
    targets: Vec<u16>,
}

impl FromStr for Instruction {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (source, targets) = s.split_once('-').unwrap();
        Ok(Self {
            source: source.parse().unwrap(),
            targets: targets
                .split(',')
                .map(|target| target.parse().unwrap())
                .collect(),
        })
    }
}

fn main() {
    answer::timer(solution);
}

fn solution() {
    let instructions = Reader::default().lines::<Instruction>();
    let grid = build_grid(&instructions);
    let middle = grid.len().isqrt() as i32 / 2;
    answer::part1(1555, grid[&Point::new(middle, middle)]);
    answer::part2(Point::new(30, 50), aligned_location(grid, 2026).unwrap());
}

fn build_grid(instructions: &[Instruction]) -> Grid<u16> {
    let mut graph: HashMap<u16, HashSet<u16>> = HashMap::default();
    for instruction in instructions {
        let source = instruction.source;
        for target in &instruction.targets {
            graph.entry(source).or_default().insert(*target);
            graph.entry(*target).or_default().insert(source);
        }
    }

    let mut grid: Grid<u16> = Grid::default();
    let mut seen: HashSet<u16> = HashSet::default();
    let size = graph.len().isqrt() as i32;

    let corner = graph
        .iter()
        .find(|(_, targets)| targets.len() == 2)
        .map(|(value, _)| value)
        .copied()
        .unwrap();
    grid.add(Point::default(), corner);
    seen.insert(corner);

    for x in 0..size - 1 {
        let source = grid[&Point::new(x, 0)];
        let right = graph[&source]
            .difference(&seen)
            .find(|target| graph[target].len() <= 3)
            .copied()
            .unwrap();
        grid.add(Point::new(x + 1, 0), right);
        seen.insert(right);
    }

    for y in 1..size {
        for x in 0..size {
            let source = grid[&Point::new(x, y - 1)];
            let below = graph[&source].difference(&seen).next().copied().unwrap();
            grid.add(Point::new(x, y), below);
            seen.insert(below);
        }
    }

    grid
}

fn aligned_location(mut grid: Grid<u16>, target: u16) -> Option<Point> {
    for _ in 0..2 {
        for _ in 0..4 {
            if let Some(offset) = alignment(&grid) {
                let point = grid.value(&target);
                return Some(point.add(offset));
            }
            grid = grid.rotate();
        }
        grid = grid.reflect();
    }
    None
}

fn alignment(grid: &Grid<u16>) -> Option<Point> {
    let offset_1 = Point::new(47, 30).sub(grid.value(&1));
    let offset_2 = Point::new(29, 59).sub(grid.value(&2));
    let offset_3 = Point::new(56, 35).sub(grid.value(&3));
    if offset_1 == offset_2 && offset_1 == offset_3 {
        Some(offset_1)
    } else {
        None
    }
}
