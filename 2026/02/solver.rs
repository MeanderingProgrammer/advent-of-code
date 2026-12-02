use aoc::prelude::*;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl FromChar for Color {
    fn from_char(ch: char) -> Option<Self> {
        match ch {
            'r' => Some(Self::Red),
            'o' => Some(Self::Orange),
            'y' => Some(Self::Yellow),
            'g' => Some(Self::Green),
            'b' => Some(Self::Blue),
            'v' => Some(Self::Violet),
            _ => None,
        }
    }
}

impl Color {
    fn index(&self) -> usize {
        match self {
            Self::Red => 0,
            Self::Orange => 1,
            Self::Yellow => 2,
            Self::Green => 3,
            Self::Blue => 4,
            Self::Violet => 5,
        }
    }

    fn distance(&self, target: &Self) -> usize {
        let start = self.index();
        let end = target.index();
        if end > start {
            end - start
        } else {
            end + 6 - start
        }
    }
}

fn main() {
    answer::timer(solution);
}

fn solution() {
    let mut colors = Reader::default().chars::<Color>();
    colors.insert(0, Color::Red);

    let part1: usize = colors
        .array_windows()
        .map(|[from, to]| from.distance(to))
        .sum();
    answer::part1(3716, part1);

    let mut part2 = 0;
    let mut current = Color::Red;
    let mut counts: HashMap<Color, usize> = HashMap::default();
    for color in colors {
        *counts.entry(color).or_default() += 1;
    }
    while let Some(count) = counts.remove(&current) {
        part2 += (count - 1) * 6;
        // the order is fixed but this is fast enough as is
        if let Some(next) = counts.keys().max_by_key(|target| current.distance(target)) {
            part2 += current.distance(next);
            current = next.clone();
        }
    }
    answer::part2(6217, part2);
}
