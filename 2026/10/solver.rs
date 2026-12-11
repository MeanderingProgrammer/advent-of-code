use aoc::prelude::*;

fn main() {
    answer::timer(solution);
}

fn solution() {
    let grids = Reader::default().groups::<Grid<char>>();
    println!("{:?}", grids.len());

    answer::part1(1, 1);
    answer::part2(1, 1);
}
