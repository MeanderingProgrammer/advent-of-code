use aoc::prelude::*;
use rayon::prelude::*;

#[derive(Debug)]
struct Buyer {
    value: usize,
    sequences: HashMap<[i8; 4], usize>,
}

impl FromStr for Buyer {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            value: s.parse().unwrap(),
            sequences: HashMap::default(),
        })
    }
}

impl Buyer {
    fn evolve(&mut self, n: usize) {
        let mut changes = Vec::default();
        for i in 0..n {
            let start = (self.value % 10) as i8;
            self.step();
            let finish = (self.value % 10) as i8;
            changes.push(finish - start);
            if i >= 3 {
                self.sequences
                    .entry([changes[i - 3], changes[i - 2], changes[i - 1], changes[i]])
                    .or_insert(finish as usize);
            }
        }
    }

    fn step(&mut self) {
        self.value ^= (self.value << 6) & 0xffffff;
        self.value ^= (self.value >> 5) & 0xffffff;
        self.value ^= (self.value << 11) & 0xffffff;
    }
}

fn main() {
    answer::timer(solution);
}

fn solution() {
    let mut buyers = Reader::default().lines();
    answer::part1(15608699004, part1(&mut buyers, 2000));
    answer::part2(1791, part2(&buyers));
}

fn part1(buyers: &mut [Buyer], n: usize) -> usize {
    buyers
        .par_iter_mut()
        .map(|buyer| {
            buyer.evolve(n);
            buyer.value
        })
        .sum()
}

fn part2(buyers: &[Buyer]) -> usize {
    let mut totals = HashMap::default();
    for buyer in buyers {
        for (&sequence, &price) in &buyer.sequences {
            *totals.entry(sequence).or_default() += price;
        }
    }
    totals.into_values().max().unwrap()
}
