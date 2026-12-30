use aoc::prelude::*;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum State {
    Clean,
    Weakened,
    Flagged,
    Infected,
}

impl FromChar for State {
    fn from_char(ch: char) -> Option<Self> {
        match ch {
            '.' => Some(Self::Clean),
            '#' => Some(Self::Infected),
            _ => None,
        }
    }
}

impl State {
    fn turn(&self, direction: &Direction) -> Direction {
        match self {
            Self::Clean => direction.left(),
            Self::Weakened => direction.clone(),
            Self::Flagged => direction.opposite(),
            Self::Infected => direction.right(),
        }
    }

    fn simplified(&self) -> Self {
        match self {
            Self::Clean => Self::Infected,
            Self::Infected => Self::Clean,
            _ => unreachable!(),
        }
    }

    fn expanded(&self) -> Self {
        match self {
            Self::Clean => Self::Weakened,
            Self::Weakened => Self::Infected,
            Self::Infected => Self::Flagged,
            Self::Flagged => Self::Clean,
        }
    }
}

#[derive(Debug)]
struct Virus {
    grid: Grid<State>,
    position: Point,
    direction: Direction,
    infections: usize,
}

impl Virus {
    fn new(grid: Grid<State>) -> Self {
        let center = grid.bounds().upper.x / 2;
        Self {
            grid,
            position: Point::new(center, center),
            direction: Direction::Up,
            infections: 0,
        }
    }

    fn burst(&mut self, transition: impl Fn(&State) -> State) {
        let position = self.position.clone();
        let current = self.grid.get(&position).unwrap_or(&State::Clean);
        self.direction = current.turn(&self.direction);
        let next = transition(current);
        self.infections += match next {
            State::Infected => 1,
            _ => 0,
        };
        self.grid.insert(position, next);
        self.position = self.position.add(&self.direction);
    }
}

fn main() {
    answer::timer(solution);
}

fn solution() {
    let grid = Reader::default().parse();
    answer::part1(5575, run(&grid, 10_000, State::simplified));
    answer::part2(2511991, run(&grid, 10_000_000, State::expanded));
}

fn run(grid: &Grid<State>, n: usize, transition: impl Fn(&State) -> State) -> usize {
    let mut virus = Virus::new(grid.clone());
    for _ in 0..n {
        virus.burst(&transition);
    }
    virus.infections
}
