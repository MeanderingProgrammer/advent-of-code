use crate::prelude::*;
use std::cmp::Eq;
use std::hash::Hash;

#[derive(Debug)]
pub struct Ids<K, V = u8> {
    values: HashMap<K, V>,
}

impl<K, V> Default for Ids<K, V> {
    fn default() -> Self {
        Self {
            values: HashMap::default(),
        }
    }
}

impl<K, V> Ids<K, V>
where
    K: Clone + Hash + Eq,
    V: Copy + Eq + TryFrom<usize>,
{
    pub fn set(&mut self, key: &K) -> V {
        let n = self.len();
        *self
            .values
            .entry(key.clone())
            .or_insert_with(|| V::try_from(n).ok().expect("too many keys"))
    }

    pub fn get(&self, key: &K) -> V {
        self.values[key]
    }

    pub fn from(&self, id: V) -> K {
        self.values
            .iter()
            .find(|(_, value)| **value == id)
            .map(|(key, _)| key.clone())
            .unwrap()
    }

    pub fn len(&self) -> usize {
        self.values.len()
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }
}
