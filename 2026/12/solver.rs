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

impl WeightedNeighbors for Room {
    type T = Point;
    type W = usize;

    fn neighbors(&self, node: &Self::T) -> impl Iterator<Item = (Self::T, Self::W)> {
        [].into_iter()
    }
}

impl Room {
    fn size(&self) -> usize {
        let n = self.recursive.len();
        assert_eq!(n, self.mundane.len());
        n.isqrt()
    }
}

fn main() {
    answer::timer(solution);
}

fn solution() {
    let data = Reader::default().lines::<String>().join("\n");
    let rooms: Vec<Room> = data
        .split("\n\n\n")
        .map(|group| group.parse().unwrap())
        .collect();

    let n = rooms[0].size();
    rooms.iter().for_each(|room| assert_eq!(n, room.size()));

    let edge = (n - 1) as i32;
    let middle = (n / 2) as i32;
    let exits = HashMap::from_iter([
        (Point::new(middle, 0), Direction::Up),
        (Point::new(0, middle), Direction::Left),
        (Point::new(middle, edge), Direction::Down),
        (Point::new(edge, middle), Direction::Right),
    ]);
    let mut room_distances = HashMap::default();
    for room in &rooms {
        let mut distances = HashMap::default();
        for (start, direction) in &exits {
            let options: HashMap<_, _> = search::bfs(room, start.clone())
                .filter(|(point, _)| point != start)
                .filter(|(point, _)| exits.contains_key(point))
                .map(|(point, distance)| (exits[&point].clone(), distance + 1))
                .collect();
            if !options.is_empty() {
                distances.insert(direction.clone(), options);
            }
        }
        if !distances.is_empty() {
            room_distances.insert(room.name, distances);
        }
    }
    println!("{:?}", room_distances);

    answer::part1(1, 1);
}
