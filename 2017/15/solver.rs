use aoc::prelude::*;
use rayon::prelude::*;

#[derive(Debug)]
struct Gen {
    value: usize,
    factor: usize,
}

impl Gen {
    fn compute(&mut self, multiple: u16) -> (Vec<u16>, Vec<u16>) {
        let (n, m) = (40_000_000, 5_000_000);
        let (mut vals, mut mods) = (Vec::with_capacity(n), Vec::with_capacity(m));
        while !Self::full(&vals) || !Self::full(&mods) {
            let value = self.next();
            if !Self::full(&vals) {
                vals.push(value);
            }
            if !Self::full(&mods) && value.is_multiple_of(multiple) {
                mods.push(value);
            }
        }
        (vals, mods)
    }

    fn next(&mut self) -> u16 {
        let value = self.value * self.factor;
        // faster value % Mersenne prime
        const MOD: usize = (1 << 31) - 1;
        let value = (value & MOD) + (value >> 31);
        self.value = if value < MOD { value } else { value - MOD };
        self.value as u16
    }

    fn full(values: &Vec<u16>) -> bool {
        values.len() == values.capacity()
    }
}

fn main() {
    answer::timer(solution);
}

fn solution() {
    let lines = Reader::default().lines::<String>();
    let [a, b] = [&lines[0], &lines[1]].map(|s| Str::nth_rev(s, ' ', 0));
    let generators = [(a, 16_807, 4), (b, 48_271, 8)];
    let values: Vec<_> = generators
        .into_par_iter()
        .map(|(value, factor, multiple)| Gen { value, factor }.compute(multiple))
        .collect();
    let (a, b) = (&values[0], &values[1]);
    answer::part1(592, matches(&a.0, &b.0));
    answer::part2(320, matches(&a.1, &b.1));
}

fn matches(a: &[u16], b: &[u16]) -> usize {
    assert_eq!(a.len(), b.len());
    std::iter::zip(a, b).filter(|(a, b)| a == b).count()
}
