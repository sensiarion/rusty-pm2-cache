use crate::cache::{Key, Payload, Storage, Ttl, DEFAULT_CACHE_SIZE};
use std::time::Duration;
use ttl_cache::TtlCache;

pub struct InMemoryCache {
  cache: TtlCache<String, String>,
}

impl InMemoryCache {
  pub fn new(capacity: Option<usize>) -> Self {
    InMemoryCache {
      cache: TtlCache::new(capacity.unwrap_or(DEFAULT_CACHE_SIZE as usize)),
    }
  }
}

impl Storage for InMemoryCache {
  fn get(&self, key: Key) -> Option<Payload> {
    self.cache.get(&key).cloned()
  }

  // #[napi]
  fn set(&mut self, key: Key, value: Payload, ttl: Ttl) -> bool {
    match self
      .cache
      .insert(key, value, Duration::from_millis(ttl as u64))
    {
      None => false,
      Some(_) => true,
    }
  }
}
