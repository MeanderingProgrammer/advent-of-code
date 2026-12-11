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
struct Maze {
    path: HashSet<Point>,
}

impl Neighbors for Maze {
    type T = Point;

    fn neighbors(&self, node: &Self::T) -> impl Iterator<Item = Self::T> {
        node.neighbors()
            .into_iter()
            .filter(|point| self.path.contains(point))
    }
}

#[derive(Debug)]
struct Region {
    path: HashSet<Point>,
    robots: Vec<Point>,
    distances: HashMap<Point, usize>,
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

        let maze = Maze { path: path.clone() };
        let distances = shelters
            .into_iter()
            .flat_map(|shelter| search::bfs(&maze, shelter))
            .collect();

        Ok(Self {
            path,
            robots,
            distances,
        })
    }
}

impl WeightedNeighbors for Region {
    type T = Vec<Point>;
    type W = usize;

    fn neighbors(&self, node: &Self::T) -> impl Iterator<Item = (Self::T, Self::W)> {
        Direction::values().into_iter().map(move |direction| {
            let next = node
                .iter()
                .map(|robot| {
                    let next = robot.add(&direction);
                    if self.path.contains(&next) {
                        next
                    } else {
                        robot.clone()
                    }
                })
                .collect();
            (next, 1)
        })
    }

    fn heuristic(&self, node: &Self::T) -> Self::W {
        node.iter()
            .map(|robot| self.distances[robot])
            .max()
            .unwrap()
    }
}

impl Region {
    fn solve(&self, broadcast: bool) -> usize {
        if !broadcast {
            return self.robots.iter().map(|robot| self.distances[robot]).sum();
        }
        search::dijkstra(self, self.robots.clone())
            .find(|(node, _)| self.heuristic(node) == 0)
            .map(|(_, weight)| weight)
            .unwrap()
    }
}

fn main() {
    answer::timer(solution);
}

fn solution() {
    let regions = Reader::default().groups::<Region>();
    answer::part1(37190016000, instructions(&regions, false));
    answer::part2(695520000, instructions(&regions, true));
}

fn instructions(regions: &[Region], broadcast: bool) -> usize {
    regions
        .iter()
        .map(|region| region.solve(broadcast))
        .product()
}
