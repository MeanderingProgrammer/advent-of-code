use aoc::prelude::*;

#[derive(Debug, Clone)]
enum Pipe {
    Vertical,
    Horizontal,
    BelowRight,
    BelowLeft,
    AboveRight,
    AboveLeft,
}

impl Pipe {
    const ALL: [Self; 6] = [
        Self::Vertical,
        Self::Horizontal,
        Self::BelowRight,
        Self::BelowLeft,
        Self::AboveRight,
        Self::AboveLeft,
    ];

    const fn mask(&self) -> u8 {
        match self {
            Self::Vertical => 1 << 0,
            Self::Horizontal => 1 << 1,
            Self::BelowRight => 1 << 2,
            Self::BelowLeft => 1 << 3,
            Self::AboveRight => 1 << 4,
            Self::AboveLeft => 1 << 5,
        }
    }

    fn print_time(&self) -> usize {
        match self {
            Self::Vertical => 2,
            Self::Horizontal => 3,
            Self::BelowRight => 5,
            Self::BelowLeft => 7,
            Self::AboveRight => 11,
            Self::AboveLeft => 13,
        }
    }

    fn directions(&self) -> &'static [Direction] {
        match self {
            Self::Vertical => &[Direction::Up, Direction::Down],
            Self::Horizontal => &[Direction::Right, Direction::Left],
            Self::BelowRight => &[Direction::Down, Direction::Right],
            Self::BelowLeft => &[Direction::Down, Direction::Left],
            Self::AboveRight => &[Direction::Up, Direction::Right],
            Self::AboveLeft => &[Direction::Up, Direction::Left],
        }
    }
}

#[derive(Debug, Clone, Default)]
struct Tile {
    candidates: u8,
}

impl From<Pipe> for Tile {
    fn from(pipe: Pipe) -> Self {
        Self {
            candidates: pipe.mask(),
        }
    }
}

impl FromChar for Tile {
    fn from_char(ch: char) -> Option<Self> {
        let candidates = match ch {
            '#' => 0,
            '.' => 0b111111,
            '|' => Pipe::Vertical.mask(),
            '-' => Pipe::Horizontal.mask(),
            'F' => Pipe::BelowRight.mask(),
            '7' => Pipe::BelowLeft.mask(),
            'L' => Pipe::AboveRight.mask(),
            'J' => Pipe::AboveLeft.mask(),
            _ => return None,
        };
        Some(Self { candidates })
    }
}

impl Tile {
    const UP: u8 = Pipe::Vertical.mask() | Pipe::AboveRight.mask() | Pipe::AboveLeft.mask();
    const DOWN: u8 = Pipe::Vertical.mask() | Pipe::BelowRight.mask() | Pipe::BelowLeft.mask();
    const RIGHT: u8 = Pipe::Horizontal.mask() | Pipe::BelowRight.mask() | Pipe::AboveRight.mask();
    const LEFT: u8 = Pipe::Horizontal.mask() | Pipe::BelowLeft.mask() | Pipe::AboveLeft.mask();

    fn obstruction(&self) -> bool {
        self.candidates == 0
    }

    fn resolved(&self) -> bool {
        self.candidates.is_power_of_two()
    }

    fn damaged(&self) -> bool {
        !self.obstruction() && !self.resolved()
    }

    fn pipe(&self) -> Option<Pipe> {
        self.resolved()
            .then(|| Pipe::ALL[self.candidates.trailing_zeros() as usize].clone())
    }

    fn pipes(&self) -> impl Iterator<Item = Pipe> + '_ {
        Pipe::ALL
            .into_iter()
            .filter(|pipe| self.candidates & pipe.mask() != 0)
    }

    fn print_time(&self) -> Option<usize> {
        self.pipe().map(|pipe| pipe.print_time())
    }

    fn directions(&self) -> &[Direction] {
        self.pipe().map_or(&[], |pipe| pipe.directions())
    }

    fn update(&mut self, above: Self, below: Self, right: Self, left: Self) {
        self.constrain(above, Self::UP, Self::DOWN);
        self.constrain(below, Self::DOWN, Self::UP);
        self.constrain(right, Self::RIGHT, Self::LEFT);
        self.constrain(left, Self::LEFT, Self::RIGHT);
    }

    fn constrain(&mut self, neighbor: Self, mask: u8, opposite: u8) {
        if neighbor.candidates & opposite == 0 {
            self.candidates &= !mask;
        } else if neighbor.candidates & !opposite == 0 {
            self.candidates &= mask;
        }
    }
}

#[derive(Debug, Clone)]
struct Puzzle {
    grid: Grid<Tile>,
    total: usize,
}

impl Puzzle {
    fn new(grid: Grid<Tile>) -> Self {
        let total = grid.iter().filter(|(_, tile)| !tile.obstruction()).count();
        Self { grid, total }
    }

    fn initialize(&mut self) {
        let pending = self
            .grid
            .iter()
            .filter(|(_, tile)| tile.damaged())
            .map(|(point, _)| point.clone())
            .collect();

        assert!(self.propagate(pending));
    }

    fn propagate(&mut self, mut queue: Vec<Point>) -> bool {
        while let Some(point) = queue.pop() {
            let mut tile = self.grid.get_or_default(&point);
            if tile.obstruction() {
                continue;
            }
            let previous = tile.candidates;
            let above = point.add(&Direction::Up);
            let below = point.add(&Direction::Down);
            let right = point.add(&Direction::Right);
            let left = point.add(&Direction::Left);
            tile.update(
                self.grid.get_or_default(&above),
                self.grid.get_or_default(&below),
                self.grid.get_or_default(&right),
                self.grid.get_or_default(&left),
            );
            if tile.obstruction() {
                return false;
            }
            if tile.candidates == previous {
                continue;
            }
            self.grid.insert(point.clone(), tile);
            if self.premature_loop(&point) {
                return false;
            }
            for neighbor in [above, below, right, left] {
                if self
                    .grid
                    .get(&neighbor)
                    .is_some_and(|tile| !tile.obstruction())
                {
                    queue.push(neighbor);
                }
            }
        }
        true
    }

    fn solve(self) -> Option<Self> {
        let point = self
            .grid
            .iter()
            .filter(|(_, tile)| tile.damaged())
            .map(|(point, _)| point)
            .min_by_key(|point| (point.y, -point.x));
        let Some(point) = point else {
            let (point, _) = self.grid.iter().find(|(_, tile)| tile.resolved())?;
            return (!self.premature_loop(point)).then_some(self);
        };
        for candidate in self.grid[point].pipes() {
            let mut next = self.clone();
            next.grid.insert(point.clone(), candidate.into());
            if next.premature_loop(point) {
                continue;
            }
            let pending = point.neighbors().to_vec();
            if !next.propagate(pending) {
                continue;
            }
            if let Some(result) = next.solve() {
                return Some(result);
            }
        }
        None
    }

    fn premature_loop(&self, start: &Point) -> bool {
        let mut current = start.clone();
        let mut previous = None;
        let mut size = 0;
        while let Some(tile) = self.grid.get(&current) {
            let next = tile
                .directions()
                .iter()
                .map(|direction| current.add(direction))
                .find(|point| Some(point) != previous.as_ref());
            let Some(next) = next else {
                break;
            };
            size += 1;
            if &next == start {
                return size != self.total;
            }
            previous = Some(current);
            current = next;
        }
        false
    }

    fn print_time(&self) -> usize {
        self.grid
            .iter()
            .filter_map(|(point, tile)| {
                let factor = 1 + point.y + (1000 * point.x);
                tile.print_time().map(|base| base * factor as usize)
            })
            .sum()
    }
}

fn main() {
    answer::timer(solution);
}

fn solution() {
    let grid = Reader::default().grid::<Tile>();
    let mut puzzle = Puzzle::new(grid);

    puzzle.initialize();
    answer::part1(7906715229, puzzle.print_time());

    let puzzle = puzzle.solve().unwrap();
    answer::part2(8701865606, puzzle.print_time());
}
