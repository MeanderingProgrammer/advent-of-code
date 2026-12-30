use aoc::prelude::*;

#[derive(Debug)]
struct Map {
    grid: Grid<u8>,
    end: Point,
}

impl Neighbors for Map {
    type T = Point;

    fn neighbors(&self, node: &Self::T) -> impl Iterator<Item = Self::T> {
        let max = self.grid[node] + 1;
        node.neighbors()
            .into_iter()
            .filter(move |neighbor| self.grid.contains_key(neighbor) && self.grid[neighbor] <= max)
    }
}

impl Map {
    fn distance(&self, start: Point) -> Option<usize> {
        search::bfs(self, start)
            .find(|(node, _)| node == &self.end)
            .map(|(_, n)| n)
    }

    fn shortest(&self, value: u8) -> Option<usize> {
        self.grid
            .values(&value)
            .into_iter()
            .filter_map(|start| self.distance(start))
            .min()
    }
}

fn main() {
    answer::timer(solution);
}

fn solution() {
    let grid = Reader::default().parse();
    let (map, start) = get_map(grid);
    answer::part1(472, map.distance(start).unwrap());
    answer::part2(465, map.shortest(index('a')).unwrap());
}

fn get_map(mut grid: Grid<u8>) -> (Map, Point) {
    let start = grid.value(&index('S'));
    grid.insert(start.clone(), index('a'));

    let end = grid.value(&index('E'));
    grid.insert(end.clone(), index('z'));

    (Map { grid, end }, start)
}

fn index(ch: char) -> u8 {
    u8::from_char(ch).unwrap()
}
