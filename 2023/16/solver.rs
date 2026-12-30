use aoc::prelude::*;
use rayon::prelude::*;

#[derive(Debug, PartialEq)]
enum Tile {
    Empty,
    SplitterVertical,
    SplitterHorizontal,
    MirrorLeft,
    MirrorRight,
}

impl FromChar for Tile {
    fn from_char(ch: char) -> Option<Self> {
        match ch {
            '.' => Some(Self::Empty),
            '|' => Some(Self::SplitterVertical),
            '-' => Some(Self::SplitterHorizontal),
            '\\' => Some(Self::MirrorLeft),
            '/' => Some(Self::MirrorRight),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct State {
    point: Point,
    direction: Direction,
}

impl State {
    fn new(point: Point, direction: Direction) -> Self {
        Self { point, direction }
    }
}

#[derive(Debug)]
struct Contraption {
    grid: Grid<Tile>,
}

impl Neighbors for Contraption {
    type T = State;

    fn neighbors(&self, node: &Self::T) -> impl Iterator<Item = Self::T> {
        let (first, second) = match (&self.grid[&node.point], &node.direction) {
            (Tile::SplitterVertical, Direction::Left | Direction::Right) => {
                (Direction::Up, Some(Direction::Down))
            }
            (Tile::SplitterHorizontal, Direction::Up | Direction::Down) => {
                (Direction::Left, Some(Direction::Right))
            }
            (Tile::MirrorLeft, Direction::Up) => (Direction::Left, None),
            (Tile::MirrorLeft, Direction::Down) => (Direction::Right, None),
            (Tile::MirrorLeft, Direction::Left) => (Direction::Up, None),
            (Tile::MirrorLeft, Direction::Right) => (Direction::Down, None),
            (Tile::MirrorRight, Direction::Up) => (Direction::Right, None),
            (Tile::MirrorRight, Direction::Down) => (Direction::Left, None),
            (Tile::MirrorRight, Direction::Left) => (Direction::Down, None),
            (Tile::MirrorRight, Direction::Right) => (Direction::Up, None),
            _ => (node.direction.clone(), None),
        };
        std::iter::once(first)
            .chain(second)
            .map(|direction| State::new(node.point.add(&direction), direction))
            .filter(|state| self.grid.contains_key(&state.point))
    }
}

impl Contraption {
    fn new(grid: Grid<Tile>) -> Self {
        Self { grid }
    }

    fn energized(&self, start: State) -> usize {
        search::bfs(self, start)
            .map(|(state, _)| state.point)
            .unique()
    }

    fn starts(&self) -> Vec<State> {
        let bounds = self.grid.bounds();
        let (start, end) = (bounds.lower.x, bounds.upper.x);
        (start..=end)
            .flat_map(move |coord| {
                [
                    State::new(Point::new(coord, start), Direction::Down),
                    State::new(Point::new(coord, end), Direction::Up),
                    State::new(Point::new(start, coord), Direction::Right),
                    State::new(Point::new(end, coord), Direction::Left),
                ]
            })
            .collect()
    }
}

fn main() {
    answer::timer(solution);
}

fn solution() {
    let grid = Reader::default().parse();
    let contraption = Contraption::new(grid);
    answer::part1(8901, part1(&contraption));
    answer::part2(9064, part2(&contraption));
}

fn part1(contraption: &Contraption) -> usize {
    contraption.energized(State::new(Point::default(), Direction::Right))
}

fn part2(contraption: &Contraption) -> usize {
    contraption
        .starts()
        .into_par_iter()
        .map(|state| contraption.energized(state))
        .max()
        .unwrap()
}
