use aoc::prelude::*;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Cave {
    Start,
    End,
    Big(u32),
    Small(u32),
}

impl FromStr for Cave {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "start" => Self::Start,
            "end" => Self::End,
            _ if Str::is_upper(s) => Self::Big(Str::lower_index(s)),
            _ => Self::Small(Str::lower_index(s)),
        })
    }
}

#[derive(Debug, Clone)]
struct Path {
    current: Cave,
    visited: BitSet,
    can_revisit: bool,
}

impl Path {
    fn new(can_revisit: bool) -> Self {
        Self {
            current: Cave::Start,
            visited: BitSet::default(),
            can_revisit,
        }
    }

    fn add(&self, cave: &Cave, id: u8) -> Option<Self> {
        let visited = matches!(cave, Cave::Small(_)) && self.visited.contains(id);
        if visited && !self.can_revisit {
            return None;
        }
        let mut next = self.clone();
        next.current = cave.clone();
        next.visited.add(id);
        next.can_revisit &= !visited;
        Some(next)
    }
}

#[derive(Debug)]
struct System {
    ids: Ids<Cave>,
    graph: HashMap<Cave, Vec<Cave>>,
}

impl FromStr for System {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut ids = Ids::default();
        let mut graph: HashMap<Cave, Vec<Cave>> = HashMap::default();
        for line in s.lines() {
            let (c1, c2) = line.split_once('-').unwrap();
            let (c1, c2): (Cave, Cave) = (c1.parse()?, c2.parse()?);
            ids.set(&c1);
            ids.set(&c2);
            graph.entry(c1.clone()).or_default().push(c2.clone());
            graph.entry(c2.clone()).or_default().push(c1.clone());
        }
        Ok(Self { ids, graph })
    }
}

impl System {
    fn paths(&self, can_revisit: bool) -> usize {
        self.count(Path::new(can_revisit))
    }

    fn count(&self, path: Path) -> usize {
        if path.current == Cave::End {
            return 1;
        }
        self.graph[&path.current]
            .iter()
            .filter(|cave| **cave != Cave::Start)
            .filter_map(|cave| path.add(cave, self.ids.get(cave)))
            .map(|next| self.count(next))
            .sum()
    }
}

fn main() {
    answer::timer(solution);
}

fn solution() {
    let system = Reader::default().parse::<System>();
    answer::part1(3497, system.paths(false));
    answer::part2(93686, system.paths(true));
}
