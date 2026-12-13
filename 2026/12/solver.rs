use aoc::prelude::*;

#[derive(Debug)]
struct Room {
    name: char,
    recursive: Grid<char>,
    mundane: Grid<char>,
}

impl FromStr for Room {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut parts = s.split("\n\n");
        Ok(Self {
            name: parts
                .next()
                .unwrap()
                .strip_prefix("Room \"")
                .unwrap()
                .strip_suffix("\":")
                .unwrap()
                .parse()
                .unwrap(),
            recursive: parts.next().unwrap().parse()?,
            mundane: parts.next().unwrap().parse()?,
        })
    }
}

impl Neighbors for Room {
    type T = Point;

    fn neighbors(&self, node: &Self::T) -> impl Iterator<Item = Self::T> {
        node.neighbors()
            .into_iter()
            .filter(|point| self.mundane.get_or_default(point) == '.')
    }
}

impl Room {
    fn size(&self) -> i32 {
        let bounds = self.recursive.bounds();
        assert_eq!(bounds, self.mundane.bounds());
        assert_eq!(0, bounds.lower.x);
        assert_eq!(0, bounds.lower.y);
        assert_eq!(bounds.upper.x, bounds.upper.y);
        bounds.upper.x + 1
    }

    fn doorways(&self) -> HashMap<Point, Direction> {
        let size = self.size();
        let edge = size - 1;
        let middle = size / 2;
        HashMap::from_iter([
            (Point::new(middle, 0), Direction::Up),
            (Point::new(0, middle), Direction::Left),
            (Point::new(middle, edge), Direction::Down),
            (Point::new(edge, middle), Direction::Right),
        ])
    }

    fn compress(&self) -> HashMap<Direction, HashMap<Direction, usize>> {
        let doorways = self.doorways();
        let mut result = HashMap::default();
        for (start, entry) in &doorways {
            let mut options = HashMap::default();
            for (end, distance) in search::bfs(self, start.clone()) {
                if let Some(exit) = doorways.get(&end)
                    && exit != entry
                {
                    options.insert(exit.clone(), distance);
                }
            }
            if !options.is_empty() {
                result.insert(entry.clone(), options);
            }
        }
        result
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct State {
    room: char,
    point: Point,
    entry: Direction,
}

impl State {
    fn advance(&self, exit: &Direction) -> Self {
        Self {
            room: self.room,
            point: self.point.add(exit),
            entry: exit.opposite(),
        }
    }
}

#[derive(Debug)]
struct Rooms {
    rooms: HashMap<char, Room>,
    distances: HashMap<char, HashMap<Direction, HashMap<Direction, usize>>>,
}

impl WeightedNeighbors for Rooms {
    type T = State;
    type W = usize;

    fn neighbors(&self, node: &Self::T) -> impl Iterator<Item = (Self::T, Self::W)> {
        self.rooms[&node.room]
            .recursive
            .get(&node.point)
            .and_then(|name| self.distances.get(name))
            .and_then(|distances| distances.get(&node.entry))
            .into_iter()
            .flatten()
            .map(|(exit, distance)| (node.advance(exit), distance + 1))
    }
}

impl Rooms {
    fn new(rooms: Vec<Room>) -> Self {
        let size = rooms[0].size();
        assert!(rooms.iter().all(|room| room.size() == size));

        let distances = rooms
            .iter()
            .map(|room| (room.name, room.compress()))
            .collect();

        let rooms = rooms.into_iter().map(|room| (room.name, room)).collect();

        Self { rooms, distances }
    }

    fn solve(&mut self, room: char, expansions: usize) -> usize {
        for _ in 0..=expansions {
            self.distances = self
                .rooms
                .keys()
                .map(|name| (*name, self.expand(*name)))
                .collect();
        }
        self.distances[&room][&Direction::Left][&Direction::Right]
    }

    fn expand(&self, name: char) -> HashMap<Direction, HashMap<Direction, usize>> {
        let doorways = self.rooms[&name].doorways();
        let mut result = HashMap::default();
        for (start, entry) in &doorways {
            let state = State {
                room: name,
                point: start.clone(),
                entry: entry.clone(),
            };
            let mut options = HashMap::default();
            for (node, distance) in search::dijkstra(self, state) {
                let end = node.point.add(&node.entry);
                let exit = node.entry.opposite();
                if &exit != entry && doorways.get(&end) == Some(&exit) {
                    options.insert(exit, distance - 1);
                }
            }
            if !options.is_empty() {
                result.insert(entry.clone(), options);
            }
        }
        result
    }
}

fn main() {
    answer::timer(solution);
}

fn solution() {
    let data = Reader::default().lines::<String>().join("\n");
    let rooms: Vec<_> = data
        .split("\n\n\n")
        .map(|group| group.parse().unwrap())
        .collect();
    let mut rooms = Rooms::new(rooms);
    answer::part1(822133334854362, rooms.solve('T', 8));
}
