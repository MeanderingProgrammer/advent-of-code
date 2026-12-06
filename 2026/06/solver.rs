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

#[derive(Debug)]
struct Lights {
    grid: Grid<u16>,
    size: i32,
}

impl Lights {
    fn new(instructions: &[Instruction]) -> Self {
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

        Self { grid, size }
    }

    fn middle(&self) -> u16 {
        let point = Point::new(self.size / 2, self.size / 2);
        self.grid[&point]
    }

    fn alignment(&self) -> Option<Point> {
        let target_1 = Point::new(47, 30);
        let target_2 = Point::new(29, 59);
        let target_3 = Point::new(56, 35);

        let actual_1 = self.grid.value(&1);
        let actual_2 = self.grid.value(&2);
        let actual_3 = self.grid.value(&3);

        let offset_1 = target_1.sub(actual_1.clone());
        let offset_2 = target_2.sub(actual_2.clone());
        let offset_3 = target_3.sub(actual_3.clone());

        if offset_1 == offset_2 && offset_1 == offset_3 {
            Some(offset_1)
        } else {
            None
        }
    }

    fn rotate(&self) -> Self {
        let mut grid = Grid::default();
        let size = self.size;
        for (point, value) in self.grid.iter() {
            grid.add(Point::new(size - 1 - point.y, point.x), *value);
        }
        Self { grid, size }
    }

    fn flip(&self) -> Self {
        let mut grid = Grid::default();
        let size = self.size;
        for (point, value) in self.grid.iter() {
            grid.add(Point::new(size - 1 - point.x, point.y), *value);
        }
        Self { grid, size }
    }
}

fn main() {
    answer::timer(solution);
}

fn solution() {
    let instructions = Reader::default().lines::<Instruction>();
    let lights = Lights::new(&instructions);
    answer::part1(1555, lights.middle());
    answer::part2(Point::new(30, 50), aligned_location(lights, 2026).unwrap());
}

fn aligned_location(mut lights: Lights, target: u16) -> Option<Point> {
    for _ in 0..2 {
        for _ in 0..4 {
            if let Some(offset) = lights.alignment() {
                let point = lights.grid.value(&target);
                return Some(point.add(offset));
            }
            lights = lights.rotate();
        }
        lights = lights.flip();
    }
    None
}
