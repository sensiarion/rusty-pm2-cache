use napi_derive::napi;
use std::time::Duration;
use ttl_cache::TtlCache;

pub trait Storage {
  fn get(&self, key: String) -> Option<&String>;

  fn set(&mut self, key: String, value: String, ttl: usize) -> bool;
}

// TODO implement ttl
// manually deref obj on expire to prevent leak (gc will not collect it)

pub struct InMemoryCache {
  cache: TtlCache<String, String>,
}

impl InMemoryCache {
  pub fn new(capacity: Option<usize>) -> Self {
    InMemoryCache {
      cache: TtlCache::new(capacity.unwrap_or(512)),
    }
  }
}

impl Storage for InMemoryCache {
  fn get(&self, key: String) -> Option<&String> {
    self.cache.get(&key)
  }

  // #[napi]
  fn set(&mut self, key: String, value: String, ttl: usize) -> bool {
    match self
      .cache
      .insert(key, value, Duration::from_millis(ttl as u64))
    {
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
  pub fn with_in_memory_cache(capacity: i64) -> napi::Result<Self> {
    if capacity <= 0 {
      return napi::Result::Err(napi::Error::from_reason(format!(
        "Wrong capacity specified. Value should be > 0. Passed: {}",
        capacity
      )));
    }
    napi::Result::Ok(Self {
      store: StorageType::InMemory(InMemoryCache::new(Option::Some(capacity as usize))),
    })
  }

  #[napi]
  pub fn get(&self, key: String) -> Option<&String> {
    match &self.store {
      StorageType::InMemory(s) => s.get(key),
    }
  }

  #[napi]
  pub fn set(&mut self, key: String, value: String, ttl: i64) -> napi::Result<bool> {
    if ttl <= 0 {
      return napi::Result::Err(napi::Error::from_reason(format!(
        "Wrong ttl specified. Value should be > 0. Passed: {}",
        ttl
      )));
    }

    let result = match &mut self.store {
      StorageType::InMemory(ref mut s) => s.set(key, value, ttl as usize),
    };

    napi::Result::Ok(result)
  }
}
