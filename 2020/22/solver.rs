use aoc::prelude::*;

#[derive(Debug, Clone)]
struct Deck {
    cards: VecDeque<u8>,
}

impl FromStr for Deck {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let cards = s
            .lines()
            .skip(1)
            .map(|value| value.parse().unwrap())
            .collect();
        Ok(Self { cards })
    }
}

impl Deck {
    fn len(&self) -> u8 {
        self.cards.len() as u8
    }

    fn empty(&self) -> bool {
        self.cards.is_empty()
    }

    fn next(&mut self) -> u8 {
        self.cards.pop_front().unwrap()
    }

    fn add(&mut self, card1: u8, card2: u8) {
        self.cards.push_back(card1);
        self.cards.push_back(card2);
    }

    fn split(&self, index: u8) -> Self {
        let cards = self.cards.iter().take(index as usize).copied().collect();
        Self { cards }
    }

    fn score(&self) -> usize {
        self.cards
            .iter()
            .enumerate()
            .map(|(i, &card)| (self.cards.len() - i) * (card as usize))
            .sum()
    }
}

#[derive(Debug)]
enum Player {
    One,
    Two,
}

const MAX_CARDS: usize = 50;
type State = [u8; MAX_CARDS + 1];

#[derive(Debug, Clone)]
struct Decks(Deck, Deck);

impl Decks {
    fn new(first: Deck, second: Deck) -> Self {
        assert!(first.cards.len() + second.cards.len() <= MAX_CARDS);
        Self(first, second)
    }

    fn score(mut self, recursive: bool) -> usize {
        match self.play(recursive) {
            Player::One => self.0.score(),
            Player::Two => self.1.score(),
        }
    }

    fn play(&mut self, recursive: bool) -> Player {
        let mut states = HashSet::default();
        while !self.done() {
            if !states.insert(self.state()) {
                return Player::One;
            }
            self.next(recursive);
        }
        if self.0.empty() {
            Player::Two
        } else {
            Player::One
        }
    }

    fn next(&mut self, recursive: bool) {
        let (card1, card2) = (self.0.next(), self.1.next());
        let winner = if recursive && self.can_split(card1, card2) {
            self.split(card1, card2).play(recursive)
        } else if card1 > card2 {
            Player::One
        } else {
            Player::Two
        };
        match winner {
            Player::One => self.0.add(card1, card2),
            Player::Two => self.1.add(card2, card1),
        }
    }

    fn done(&self) -> bool {
        self.0.empty() || self.1.empty()
    }

    fn state(&self) -> State {
        let mut state = [0; MAX_CARDS + 1];
        let offset = self.0.cards.len() + 1;
        for (i, &card) in self.0.cards.iter().enumerate() {
            state[i] = card;
        }
        for (i, &card) in self.1.cards.iter().enumerate() {
            state[offset + i] = card;
        }
        state
    }

    fn can_split(&self, i1: u8, i2: u8) -> bool {
        i1 <= self.0.len() && i2 <= self.1.len()
    }

    fn split(&self, i1: u8, i2: u8) -> Self {
        Self::new(self.0.split(i1), self.1.split(i2))
    }
}

fn main() {
    answer::timer(solution);
}

fn solution() {
    let decks = Reader::default().split::<Deck>("\n\n");
    let decks = Decks::new(decks[0].clone(), decks[1].clone());
    answer::part1(32102, decks.clone().score(false));
    answer::part2(34173, decks.clone().score(true));
}
