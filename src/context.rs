use rustc_hash::FxHashMap;
use std::any::Any;

use crate::{CacheKey, ParseError, Pos};

pub struct Context {
    pub cache: FxHashMap<CacheKey, Box<dyn Any>>,
    pub source: Vec<char>,
    pub lr_stack: Vec<CacheKey>,
    call_path: Vec<CacheKey>,
    pending_evictions: FxHashMap<CacheKey, Vec<CacheKey>>,
}

impl Context {
    #[cfg(test)]
    pub(crate) fn verification_state(&self) -> (&[CacheKey], &FxHashMap<CacheKey, Vec<CacheKey>>) {
        (&self.call_path, &self.pending_evictions)
    }

    pub fn new(source: impl Into<String>) -> Self {
        Context {
            cache: FxHashMap::default(),
            source: source.into().chars().collect(),
            lr_stack: Vec::new(),
            call_path: Vec::new(),
            pending_evictions: FxHashMap::default(),
        }
    }

    pub(crate) fn clone_source(&self) -> String {
        self.source.iter().collect()
    }

    pub(crate) fn error_at(&self, pos: Pos, reason: impl Into<String>) -> ParseError {
        ParseError {
            source: self.clone_source(),
            pos,
            reason: reason.into(),
        }
    }

    pub(crate) fn push_call_path(&mut self, key: CacheKey) {
        self.call_path.push(key);
    }

    pub(crate) fn pop_call_path(&mut self, key: CacheKey) {
        debug_assert_eq!(self.call_path.last(), Some(&key));
        self.call_path.pop();
    }

    pub(crate) fn schedule_cache_eviction(&mut self, key: CacheKey) {
        let dependents = self.pending_evictions.entry(key).or_default();

        for &ancestor in self.call_path.iter().rev() {
            if ancestor == key {
                break;
            } else {
                dependents.push(ancestor);
            }
        }
    }

    pub(crate) fn execute_cache_eviction(&mut self, key: CacheKey) {
        let Some(dependents) = self.pending_evictions.get(&key).cloned() else {
            return;
        };

        for dependent in dependents {
            self.execute_cache_eviction(dependent);
            self.cache.remove(&dependent);
        }
    }

    pub(crate) fn invalidate_inactive_seeds(&mut self, key: CacheKey) {
        let mut affected = vec![key];
        let mut cursor = 0;
        while cursor < affected.len() {
            for (&seed, dependents) in &self.pending_evictions {
                if dependents.contains(&affected[cursor])
                    && !self.call_path.contains(&seed)
                    && !affected.contains(&seed)
                {
                    affected.push(seed);
                }
            }
            cursor += 1;
        }
        let mut seeds = affected[1..].to_vec();
        seeds.sort_unstable();
        for seed in seeds {
            self.execute_cache_eviction(seed);
            self.cache.remove(&seed);
            self.clear_cache_eviction_schedule(seed);
        }
    }

    pub(crate) fn clear_cache_eviction_schedule(&mut self, key: CacheKey) {
        let Some(dependents) = self.pending_evictions.remove(&key) else {
            return;
        };

        for dependent in dependents {
            self.clear_cache_eviction_schedule(dependent)
        }
    }
}
