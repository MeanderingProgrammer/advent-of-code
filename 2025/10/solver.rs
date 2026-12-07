use aoc::prelude::*;
use std::str::FromStr;

#[derive(Debug)]
struct Machine {
    diagram: Vec<bool>,
    joltage: Vec<usize>,
    buttons: Vec<Vec<usize>>,
}

impl FromStr for Machine {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        fn csv(s: &str) -> Vec<usize> {
            s[1..s.len() - 1]
                .split(',')
                .map(|value| value.parse().unwrap())
                .collect()
        }

        // "[.#] (1) (1,2) (2) {1,2}"
        let mut parts = s.split(' ').collect::<Vec<_>>();

        // "[.#]" | [false, true]
        let diagram = parts.remove(0);
        let diagram = diagram[1..diagram.len() - 1]
            .chars()
            .map(|ch| ch == '#')
            .collect();
        // "{1,2}" | [1, 2]
        let joltage = csv(parts.pop().unwrap());
        // ["(1)", "(1,2)", "(2)"] | [[1], [1, 2], [2]]
        let buttons = parts.into_iter().map(csv).collect();

        Ok(Self {
            diagram,
            joltage,
            buttons,
        })
    }
}

impl GraphSearch for Machine {
    type T = Vec<bool>;

    fn neighbors(&self, node: &Self::T) -> impl Iterator<Item = Self::T> {
        self.buttons.iter().map(|button| {
            let mut neighbor = node.clone();
            for value in button {
                neighbor[*value] = !neighbor[*value];
            }
            neighbor
        })
    }
}

impl Machine {
    fn start(&self) -> usize {
        self.bfs(vec![false; self.diagram.len()])
            .find(|(state, _)| state == &self.diagram)
            .map(|(_, n)| n)
            .unwrap()
    }

    fn configure(&self) -> usize {
        let mut matrix: Matrix = self
            .joltage
            .iter()
            .enumerate()
            .map(|(i, joltage)| {
                let mut row = self
                    .buttons
                    .iter()
                    .map(|button| if button.contains(&i) { 1.0 } else { 0.0 })
                    .collect::<Vec<_>>();
                row.push(*joltage as f64);
                row
            })
            .collect();
        let n = self.buttons.len();

        matrix.rref(n);

        let mut pivots = Vec::default();
        for row in matrix.iter() {
            match (0..n).find(|i| row[*i].abs() > Matrix::EPSILON) {
                Some(i) => pivots.push((i, row)),
                None => assert!(row[n].abs() < Matrix::EPSILON),
            }
        }

        if pivots.len() == n {
            return pivots.iter().map(|(_, row)| row[n].round() as usize).sum();
        }

        let free = (0..n)
            .filter(|i| !pivots.iter().any(|(j, _)| i == j))
            .collect::<Vec<_>>();

        let bounds = free.iter().map(|i| self.bound(*i)).collect::<Vec<_>>();

        let mut best = usize::MAX;
        let mut presses = vec![0; free.len()];
        loop {
            let mut total = presses.iter().sum();
            let mut valid = true;
            for (_, row) in &pivots {
                let contribution = free
                    .iter()
                    .zip(&presses)
                    .map(|(&i, &p)| row[i] * p as f64)
                    .sum::<f64>();
                let value = row[n] - contribution;
                let rounded = value.round();
                total += rounded as usize;
                if rounded < 0.0 || (value - rounded).abs() > Matrix::EPSILON || total >= best {
                    valid = false;
                    break;
                }
            }
            if valid {
                best = best.min(total);
            }
            let Some(i) = (0..free.len()).find(|&i| presses[i] < bounds[i]) else {
                break;
            };
            presses[..i].fill(0);
            presses[i] += 1;
        }
        best
    }

    fn bound(&self, button: usize) -> usize {
        self.buttons[button]
            .iter()
            .map(|i| self.joltage[*i])
            .min()
            .unwrap_or(0)
    }
}

fn main() {
    answer::timer(solution);
}

fn solution() {
    let machines = Reader::default().lines::<Machine>();
    answer::part1(522, machines.iter().map(Machine::start).sum());
    answer::part2(18105, machines.iter().map(Machine::configure).sum());
}
