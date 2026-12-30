use crate::prelude::*;
use std::fmt::Debug;

#[derive(Debug)]
pub struct Str;

impl Str {
    pub fn is_upper(s: &str) -> bool {
        s.chars().all(|ch| ch.is_uppercase())
    }

    pub fn first(s: &str) -> char {
        s.chars().next().unwrap()
    }

    pub fn lower_index(s: &str) -> u32 {
        s.to_lowercase()
            .chars()
            .enumerate()
            .map(|(i, ch)| 26u32.pow(i as u32) * (Char::lower_index(ch) as u32))
            .sum()
    }

    pub fn nth<T: FromStr<Err: Debug>>(s: &str, pat: char, n: usize) -> T {
        let value = s.split(pat).nth(n).unwrap();
        value.trim().parse().unwrap()
    }

    pub fn nth_rev<T: FromStr<Err: Debug>>(s: &str, pat: char, n: usize) -> T {
        let values: Vec<_> = s.split(pat).collect();
        let value = values[values.len() - 1 - n];
        value.trim().parse().unwrap()
    }

    pub fn enclosed(s: &str, open: char, close: char) -> Option<&str> {
        let (start, end) = (s.find(open)?, s.rfind(close)?);
        Some(&s[start + 1..end])
    }
}
