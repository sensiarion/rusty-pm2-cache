use napi::bindgen_prelude::Buffer;
use crate::implementations::in_memory::InMemoryCache;
use crate::implementations::interprocess::InterProcessCache;
use napi_derive::napi;

pub type Key = String;
pub type Payload = String;

pub type Ttl = usize;

pub const DEFAULT_CACHE_SIZE: i64 = 512;

pub trait Storage {
  fn get(&self, key: Key) -> Option<Payload>;

  fn set(&mut self, key: Key, value: Payload, ttl: Ttl) -> bool;
}

// TODO: second attempt to work with refs from js

enum StorageType {
  InMemory(InMemoryCache),
  Shared(InterProcessCache),
}

// TODO pop method
#[napi]
pub struct Cache {
  store: StorageType,
}

#[napi]
impl Cache {
  #[napi(factory)]
  pub fn with_in_memory_cache(capacity: Option<i64>) -> napi::Result<Self> {
    let cap = capacity.unwrap_or(DEFAULT_CACHE_SIZE);
    if cap <= 0 {
      return napi::Result::Err(napi::Error::from_reason(format!(
        "Wrong capacity specified. Value should be > 0. Passed: {}",
        cap
      )));
    }
    napi::Result::Ok(Self {
      store: StorageType::InMemory(InMemoryCache::new(Option::Some(cap as usize))),
    })
  }

  #[napi(factory)]
  pub fn with_shared_cache(
    capacity: Option<i64>,
    sync_key: String,
    node_id: String,
  ) -> napi::Result<Self> {
    let cap = capacity.unwrap_or(DEFAULT_CACHE_SIZE);
    if cap <= 0 {
      return napi::Result::Err(napi::Error::from_reason(format!(
        "Wrong capacity specified. Value should be > 0. Passed: {}",
        cap
      )));
    }

    match InterProcessCache::new(
      Some(cap as usize),
      sync_key.as_str(),
      node_id.as_str(),
      Some(sync_key.as_str()),
    ) {
      Ok(cache) => napi::Result::Ok(Self {
        store: StorageType::Shared(cache),
      }),
      Err(e) => napi::Result::Err(napi::Error::new(napi::Status::GenericFailure, e.msg)),
    }

    // napi::Result::Ok(Self {
    //   store: StorageType::Shared(InterProcessCache::new(Some(cap as usize),sync_key.as_str(), node_id.as_str()))
    // })
  }

  #[napi]
  pub fn get(&self, key: Key) -> Option<Key> {
    match &self.store {
      StorageType::InMemory(s) => s.get(key),
      StorageType::Shared(s) => s.get(key),
    }
  }

  #[napi]
  pub fn set(&mut self, key: Key, value: Payload, ttl: i64) -> napi::Result<bool> {
    if ttl <= 0 {
      return napi::Result::Err(napi::Error::from_reason(format!(
        "Wrong ttl specified. Value should be > 0. Passed: {}",
        ttl
      )));
    }

    let result = match &mut self.store {
      StorageType::InMemory(ref mut s) => s.set(key, value, ttl as Ttl),
      StorageType::Shared(ref mut s) => s.set(key, value, ttl as Ttl),
    };

    napi::Result::Ok(result)
  }
}
