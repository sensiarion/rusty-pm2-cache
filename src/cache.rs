use napi::bindgen_prelude::{Object, ObjectRef};
use napi_derive::napi;
use std::collections::HashMap;
use std::ops::Deref;
use std::time::Duration;
use ttl_cache::TtlCache;

pub trait Storage {
  fn get(&self, key: String) -> Option<&String>;

  fn set(&mut self, key: String, value: String, ttl: u64) -> bool;
}

// TODO implement ttl
// manually deref obj on expire to prevent leak (gc will not collect it)

pub struct InMemoryCache {
  cache: TtlCache<String, String>,
}

impl InMemoryCache {
  pub fn new(capacity:Option<usize>) -> Self {
    InMemoryCache {
      cache: TtlCache::new(capacity.unwrap_or(512))
    }
  }
}

impl Storage for InMemoryCache {
  fn get(&self, key: String) -> Option<&String> {
    self.cache.get(&key)

  }

  // #[napi]
  fn set(&mut self, key: String, value: String, ttl: u64) -> bool {
    match self.cache.insert(key, value, Duration::from_millis(ttl)) {
      None => false,
      Some(_) => true,
    }
  }
}

enum StorageType {
  InMemory(InMemoryCache),
}


// TODO pop method
#[napi]
pub struct Cache {
  store: StorageType,
}

#[napi]
impl Cache {
  #[napi(factory)]
  pub fn with_in_memory_cache() -> Self {
    Self {
      store: StorageType::InMemory(InMemoryCache::new()),
    }
  }

  #[napi]
  pub fn get(&self, key: String) -> Option<&String> {
    match &self.store {
      StorageType::InMemory(s) => s.get(key),
    }
  }

  #[napi]
  pub fn set(&mut self, key: String, value: String, ttl: Option<i64>) -> bool {
    // let obj_ref = value.create_ref().unwrap();

    match &mut self.store {
      StorageType::InMemory(ref mut s) => s.set(key, value, ttl),
    }
  }
}
