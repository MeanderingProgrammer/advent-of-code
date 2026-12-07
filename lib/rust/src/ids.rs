use crate::prelude::*;
use std::cmp::Eq;
use std::hash::Hash;

#[derive(Debug, Default)]
pub struct Ids<K> {
    values: HashMap<K, usize>,
}

impl<K> Ids<K>
where
    K: Clone + Hash + Eq,
{
    pub fn set(&mut self, key: &K) -> usize {
        let n = self.values.len();
        *self.values.entry(key.clone()).or_insert(n)
    }

    pub fn get(&self, key: &K) -> usize {
        *self.values.get(key).unwrap()
    }

    pub fn from(&self, id: usize) -> K {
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
