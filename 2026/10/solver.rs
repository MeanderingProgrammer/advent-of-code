use aoc::prelude::*;

#[derive(Debug, PartialEq)]
enum Tile {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl FromChar for Tile {
    fn from_char(ch: char) -> Option<Self> {
        match ch {
            '.' => Some(Self::Path),
            '#' => Some(Self::Crystal),
            '@' => Some(Self::Robot),
            'S' => Some(Self::Shelter),
            _ => None,
        }
    }
}

#[derive(Debug)]
struct Region {
    path: HashSet<Point>,
    robots: Vec<Point>,
    shelters: Vec<Point>,
    broadcast: bool,
}

impl FromStr for Region {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let grid: Grid<Tile> = s.parse()?;

        let robots = grid.values(&Tile::Robot);
        let shelters = grid.values(&Tile::Shelter);

        let mut path: HashSet<Point> = grid.values(&Tile::Path).into_iter().collect();
        path.extend(robots.clone());
        path.extend(shelters.clone());

        Ok(Self {
            path,
            robots,
            shelters,
            broadcast: false,
        })
    }
}

impl GraphSearch for Region {
    type T = Vec<Point>;

    fn neighbors(&self, node: &Self::T) -> impl Iterator<Item = Self::T> {
        let index = self.unsafe_robot(node);
        Direction::values().into_iter().map(move |direction| {
            node.iter()
                .enumerate()
                .map(|(i, robot)| {
                    if self.broadcast || index == Some(i) {
                        let next = robot.add(&direction);
                        if self.path.contains(&next) {
                            return next;
                        }
                    }
                    robot.clone()
                })
                .collect()
        })
    }
}

impl Region {
    fn solve(&self) -> usize {
        let result = self
            .bfs(self.robots.clone())
            .find(|(state, _)| self.unsafe_robot(state).is_none())
            .map(|(_, n)| n)
            .unwrap();
        println!("RESULT = {result}");
        result
    }

    fn unsafe_robot(&self, robots: &[Point]) -> Option<usize> {
        robots
            .iter()
            .enumerate()
            .find(|(_, robot)| !self.shelters.contains(robot))
            .map(|(i, _)| i)
    }

    fn enable_broadcast(&mut self) {
        self.broadcast = true;
    }
}

fn main() {
    answer::timer(solution);
}

fn solution() {
    let mut regions = Reader::default().groups::<Region>();
    answer::part1(37190016000, instructions(&regions));
    regions.iter_mut().for_each(Region::enable_broadcast);
    answer::part2(695520000, instructions(&regions));
}

fn instructions(regions: &[Region]) -> usize {
    regions.iter().map(|region| region.solve()).product()
}
