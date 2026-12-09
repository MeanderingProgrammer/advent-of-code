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

impl std::fmt::Display for Pipe {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let ch = match self {
            Self::Vertical => '|',
            Self::Horizontal => '-',
            Self::BelowRight => 'F',
            Self::BelowLeft => '7',
            Self::AboveRight => 'L',
            Self::AboveLeft => 'J',
        };
        write!(f, "{ch}")
    }
}

impl Pipe {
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

    fn directions(&self) -> &[Direction] {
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
    candidates: Vec<Pipe>,
}

impl FromChar for Tile {
    fn from_char(ch: char) -> Option<Self> {
        let candidates = match ch {
            '#' => vec![],
            '.' => vec![
                Pipe::Vertical,
                Pipe::Horizontal,
                Pipe::BelowRight,
                Pipe::BelowLeft,
                Pipe::AboveRight,
                Pipe::AboveLeft,
            ],
            '|' => vec![Pipe::Vertical],
            '-' => vec![Pipe::Horizontal],
            'F' => vec![Pipe::BelowRight],
            '7' => vec![Pipe::BelowLeft],
            'L' => vec![Pipe::AboveRight],
            'J' => vec![Pipe::AboveLeft],
            _ => return None,
        };
        Some(Self { candidates })
    }
}

impl std::fmt::Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.candidates.as_slice() {
            [] => write!(f, "#"),
            [pipe] => write!(f, "{pipe}"),
            _ => write!(f, "."),
        }
    }
}

impl Tile {
    fn obstruction(&self) -> bool {
        self.candidates.is_empty()
    }

    fn damaged(&self) -> bool {
        self.candidates.len() > 1
    }

    fn resolved(&self) -> bool {
        self.candidates.len() == 1
    }

    fn print_time(&self) -> Option<usize> {
        match self.candidates.as_slice() {
            [pipe] => Some(pipe.print_time()),
            _ => None,
        }
    }

    fn directions(&self) -> &[Direction] {
        match self.candidates.as_slice() {
            [pipe] => pipe.directions(),
            _ => &[],
        }
    }

    fn connected(&self, direction: &Direction) -> bool {
        !self.candidates.is_empty()
            && self
                .candidates
                .iter()
                .all(|pipe| pipe.directions().contains(direction))
    }

    fn blocked(&self, direction: &Direction) -> bool {
        self.candidates
            .iter()
            .all(|pipe| !pipe.directions().contains(direction))
    }

    fn update(&mut self, above: Self, below: Self, right: Self, left: Self) {
        let above_connected = above.connected(&Direction::Down);
        let below_connected = below.connected(&Direction::Up);
        let right_connected = right.connected(&Direction::Left);
        let left_connected = left.connected(&Direction::Right);

        let above_blocked = above.blocked(&Direction::Down);
        let below_blocked = below.blocked(&Direction::Up);
        let right_blocked = right.blocked(&Direction::Left);
        let left_blocked = left.blocked(&Direction::Right);

        self.candidates.retain(|pipe| {
            let directions = pipe.directions();

            let up = directions.contains(&Direction::Up);
            let down = directions.contains(&Direction::Down);
            let right = directions.contains(&Direction::Right);
            let left = directions.contains(&Direction::Left);

            (!above_connected || up)
                && (!below_connected || down)
                && (!right_connected || right)
                && (!left_connected || left)
                && (!above_blocked || !up)
                && (!below_blocked || !down)
                && (!right_blocked || !right)
                && (!left_blocked || !left)
        });
    }
}

fn main() {
    answer::timer(solution);
}

fn solution() {
    let mut grid = Reader::default().grid::<Tile>();

    let pending = grid
        .iter()
        .filter(|(_, tile)| !tile.obstruction())
        .map(|(point, _)| point.clone())
        .collect();
    assert!(propagate(&mut grid, pending));
    answer::part1(7906715229, print_time(&grid));

    let total = grid.iter().filter(|(_, tile)| !tile.obstruction()).count();
    let grid = solve(grid, total).unwrap();
    answer::part2(2663193, print_time(&grid));
}

fn propagate(grid: &mut Grid<Tile>, mut queue: Vec<Point>) -> bool {
    while let Some(point) = queue.pop() {
        let mut tile = grid.get_or_default(&point);
        if tile.obstruction() {
            continue;
        }

        let above = point.add(&Direction::Up);
        let below = point.add(&Direction::Down);
        let right = point.add(&Direction::Right);
        let left = point.add(&Direction::Left);

        let previous = tile.candidates.len();

        tile.update(
            grid.get_or_default(&above),
            grid.get_or_default(&below),
            grid.get_or_default(&right),
            grid.get_or_default(&left),
        );

        if tile.candidates.is_empty() {
            return false;
        }

        if tile.candidates.len() != previous {
            grid.add(point, tile);
            for neighbor in [above, below, right, left] {
                if grid
                    .get(&neighbor)
                    .is_some_and(|tile| !tile.candidates.is_empty())
                {
                    queue.push(neighbor);
                }
            }
        }
    }
    true
}

fn solve(grid: Grid<Tile>, total: usize) -> Option<Grid<Tile>> {
    let mut pending = grid
        .iter()
        .filter(|(_, tile)| tile.damaged())
        .map(|(point, _)| point.clone())
        .collect::<Vec<_>>();

    pending.sort_by_key(|point| (point.y, point.x));

    if pending.is_empty() {
        let (point, _) = grid.iter().find(|(_, tile)| tile.resolved())?;
        let valid = loop_size(&grid, point) == Some(total);
        return valid.then_some(grid);
    }
    println!("{}", pending.len());

    let point = pending.pop().unwrap();
    let candidates = grid[&point].candidates.clone();

    for candidate in candidates {
        let mut next = grid.clone();
        next.add(
            point.clone(),
            Tile {
                candidates: vec![candidate],
            },
        );

        if loop_size(&next, &point).is_some_and(|size| size != total) {
            continue;
        }

        let pending = vec![
            point.add(&Direction::Up),
            point.add(&Direction::Down),
            point.add(&Direction::Right),
            point.add(&Direction::Left),
        ];

        if !propagate(&mut next, pending) {
            continue;
        }

        if let Some(result) = solve(next, total) {
            return Some(result);
        }
    }

    None
}

fn loop_size(grid: &Grid<Tile>, start: &Point) -> Option<usize> {
    let mut current = start.clone();
    let mut previous = None;
    let mut size = 0;

    loop {
        let tile = grid.get(&current)?;
        let next = tile
            .directions()
            .iter()
            .map(|direction| current.add(direction))
            .find(|point| Some(point) != previous.as_ref())?;

        size += 1;

        if &next == start {
            return Some(size);
        }

        previous = Some(current);
        current = next;
    }
}

fn print_time(grid: &Grid<Tile>) -> usize {
    grid.iter()
        .filter_map(|(point, tile)| {
            let factor = 1 + point.y + (1000 * point.x);
            tile.print_time().map(|base| base * factor as usize)
        })
        .sum()
}
