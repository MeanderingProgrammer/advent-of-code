use aoc::prelude::*;

#[derive(Debug)]
struct Animator {
    force_corners: bool,
    on: HashSet<Point>,
    next: HashSet<Point>,
    min: Point,
    max: Point,
}

impl Animator {
    fn add_corners(&mut self) {
        if self.force_corners {
            self.on.insert(self.min.clone());
            self.on.insert(Point::new(self.min.x, self.max.y));
            self.on.insert(Point::new(self.max.x, self.min.y));
            self.on.insert(self.max.clone());
        }
    }

    fn step(&mut self) {
        self.next.clear();
        for x in self.min.x..=self.max.x {
            for y in self.min.y..=self.max.y {
                let point = Point::new(x, y);
                let n = self.neighbors_on(&point);
                if n == 3 || (n == 2 && self.on.contains(&point)) {
                    self.next.insert(point);
                }
            }
        }
        std::mem::swap(&mut self.on, &mut self.next);
        self.add_corners();
    }

    fn neighbors_on(&self, point: &Point) -> usize {
        point
            .all_neighbors()
            .iter()
            .filter(|point| self.on.contains(point))
            .count()
    }

    fn lights_on(&self) -> usize {
        self.on.len()
    }
}

fn main() {
    answer::timer(solution);
}

fn solution() {
    let grid = Reader::default().parse();
    answer::part1(1061, run(&grid, false));
    answer::part2(1006, run(&grid, true));
}

fn run(grid: &Grid<char>, force_corners: bool) -> usize {
    let bound = grid.bounds();
    let mut animator = Animator {
        force_corners,
        on: grid.values(&'#').into_iter().collect(),
        next: HashSet::default(),
        min: bound.lower.clone(),
        max: bound.upper.clone(),
    };
    animator.add_corners();
    for _ in 0..100 {
        animator.step();
    }
    animator.lights_on()
}
