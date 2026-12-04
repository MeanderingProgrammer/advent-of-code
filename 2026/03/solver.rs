use aoc::prelude::*;

#[derive(Debug, PartialEq)]
enum Element {
    Tree,
    Ground,
}

impl FromChar for Element {
    fn from_char(ch: char) -> Option<Self> {
        match ch {
            '#' => Some(Self::Tree),
            '.' => Some(Self::Ground),
            _ => None,
        }
    }
}

fn main() {
    answer::timer(solution);
}

fn solution() {
    let grid = Reader::default().grid::<Element>();
    let (part1, part2) = count_squares(&grid);
    answer::part1(394, part1);
    answer::part2(1968, part2);
}

fn count_squares(grid: &Grid<Element>) -> (usize, usize) {
    let mut part1 = 0;
    let mut part2 = 0;
    let mut points = grid.values(&Element::Tree);
    points.sort_by_key(|point| (point.y, point.x));
    for (i, top_left) in points.iter().enumerate() {
        for bottom_left in points.iter().skip(i + 1) {
            if bottom_left.x > top_left.x || bottom_left.y <= top_left.y {
                continue;
            }
            let dx = top_left.x - bottom_left.x;
            let dy = bottom_left.y - top_left.y;
            let top_right = top_left.add(Point::new(dy, dx));
            let bottom_right = bottom_left.add(Point::new(dy, dx));
            if grid.is(&top_right, &Element::Tree) && grid.is(&bottom_right, &Element::Tree) {
                if dx == 0 {
                    part1 += 1;
                }
                part2 += 1;
            }
        }
    }
    (part1, part2)
}
