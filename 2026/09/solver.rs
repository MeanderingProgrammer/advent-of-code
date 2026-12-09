use aoc::prelude::*;

#[derive(Debug, Clone, Default, PartialEq)]
enum Tile {
    #[default]
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    BelowRight,
    BelowLeft,
    AboveRight,
    AboveLeft,
}

impl FromChar for Tile {
    fn from_char(ch: char) -> Option<Self> {
        match ch {
            '#' => Some(Self::Obstruction),
            '.' => Some(Self::Damaged),
            '|' => Some(Self::Vertical),
            '-' => Some(Self::Horizontal),
            'F' => Some(Self::BelowRight),
            '7' => Some(Self::BelowLeft),
            'L' => Some(Self::AboveRight),
            'J' => Some(Self::AboveLeft),
            _ => None,
        }
    }
}

impl std::fmt::Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let ch = match self {
            Self::Obstruction => '#',
            Self::Damaged => '.',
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

impl Tile {
    fn print_time(&self) -> Option<usize> {
        match self {
            Self::Vertical => Some(2),
            Self::Horizontal => Some(3),
            Self::BelowRight => Some(5),
            Self::BelowLeft => Some(7),
            Self::AboveRight => Some(11),
            Self::AboveLeft => Some(13),
            _ => None,
        }
    }

    fn resolve(above: Self, below: Self, right: Self, left: Self) -> Option<Self> {
        let above_connected = matches!(above, Self::Vertical | Self::BelowRight | Self::BelowLeft);
        let below_connected = matches!(below, Self::Vertical | Self::AboveRight | Self::AboveLeft);
        let right_connected = matches!(right, Self::Horizontal | Self::AboveLeft | Self::BelowLeft);
        let left_connected = matches!(left, Self::Horizontal | Self::AboveRight | Self::BelowRight);
        let connected = match (
            above_connected,
            below_connected,
            right_connected,
            left_connected,
        ) {
            (true, true, false, false) => Some(Self::Vertical),
            (false, false, true, true) => Some(Self::Horizontal),
            (false, true, true, false) => Some(Self::BelowRight),
            (false, true, false, true) => Some(Self::BelowLeft),
            (true, false, true, false) => Some(Self::AboveRight),
            (true, false, false, true) => Some(Self::AboveLeft),
            _ => None,
        };
        if let Some(result) = connected {
            return Some(result);
        }

        let above_blocked = !above_connected && above != Self::Damaged;
        let below_blocked = !below_connected && below != Self::Damaged;
        let right_blocked = !right_connected && right != Self::Damaged;
        let left_blocked = !left_connected && left != Self::Damaged;
        match (above_blocked, below_blocked, right_blocked, left_blocked) {
            (false, false, true, true) => Some(Self::Vertical),
            (true, true, false, false) => Some(Self::Horizontal),
            (true, false, false, true) => Some(Self::BelowRight),
            (true, false, true, false) => Some(Self::BelowLeft),
            (false, true, false, true) => Some(Self::AboveRight),
            (false, true, true, false) => Some(Self::AboveLeft),
            _ => None,
        }
    }
}

fn main() {
    answer::timer(solution);
}

fn solution() {
    let mut grid = Reader::default().grid::<Tile>();

    let mut changed = true;
    while changed {
        changed = false;
        let damaged = grid.values(&Tile::Damaged);
        for point in damaged {
            let above = grid.get_or_default(&point.add(&Direction::Up));
            let below = grid.get_or_default(&point.add(&Direction::Down));
            let right = grid.get_or_default(&point.add(&Direction::Right));
            let left = grid.get_or_default(&point.add(&Direction::Left));
            if let Some(resolved) = Tile::resolve(above, below, right, left) {
                changed = true;
                grid.add(point, resolved);
            }
        }
    }

    answer::part1(7906715229, print_time(&grid));
    answer::part2(1, 1);
}

fn print_time(grid: &Grid<Tile>) -> usize {
    grid.iter()
        .filter_map(|(point, tile)| {
            let factor = 1 + point.y + (1000 * point.x);
            tile.print_time().map(|base| base * factor as usize)
        })
        .sum()
}
