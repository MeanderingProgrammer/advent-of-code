use aoc::prelude::*;

const THRESHOLD: usize = 1 << 16;

fn main() {
    answer::timer(solution);
}

fn solution() {
    let values = Reader::default().split(",");
    answer::part1(240, run(&values, 2_020));
    answer::part2(505, run(&values, 30_000_000));
}

fn run(values: &[usize], n: usize) -> usize {
    let mut spoken = vec![0; n];
    let mut seen = vec![BitSet::default(); n / 64];

    for i in 0..values.len() - 1 {
        spoken[values[i]] = (i + 1) as u32;
    }

    let mut current = *values.last().unwrap();
    for i in values.len()..n {
        let previous = if current < THRESHOLD {
            std::mem::replace(&mut spoken[current], i as u32)
        } else {
            let base = current / 64;
            let offset = (current % 64) as u8;
            if seen[base].contains(offset) {
                std::mem::replace(&mut spoken[current], i as u32)
            } else {
                seen[base].add(offset);
                spoken[current] = i as u32;
                0
            }
        } as usize;
        current = if previous == 0 { 0 } else { i - previous };
    }
    current
}
