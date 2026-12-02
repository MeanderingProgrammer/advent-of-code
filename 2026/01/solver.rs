use aoc::prelude::*;

fn main() {
    answer::timer(solution);
}

fn solution() {
    let ids = Reader::default().lines::<usize>();

    let mut counts: HashMap<usize, usize> = HashMap::default();
    for id in ids {
        *counts.entry(id).or_default() += 1;
    }

    let mut pairs: Vec<_> = counts.into_iter().collect();
    pairs.sort_by_key(|(_, count)| *count);

    let part1: usize = pairs.iter().rev().take(3).map(|(id, _)| id).product();
    answer::part1(51261734, part1);

    let part2: usize = pairs.iter().take(3).map(|(id, _)| id).product();
    answer::part2(317759715, part2);
}
