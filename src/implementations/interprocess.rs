use crate::cache::{Key, Payload, Storage, Ttl, DEFAULT_CACHE_SIZE};
use crate::implementations::interprocess::Message::Append;
use ipmb::{label, EndpointReceiver, MessageBox, SendError};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use std::thread;
use std::thread::JoinHandle;
use std::time::Duration;
use ttl_cache::TtlCache;
use type_uuid::TypeUuid;

#[derive(Serialize, Deserialize, Debug, TypeUuid)]
#[uuid = "83c4a90c-bfb9-4a97-8437-e59feb12f047"]
struct AppendMessage {
  key: Key,
  payload: Payload,
  ttl: Ttl,
}

type NodeId = String;

/// Broadcasting between processes messages
#[derive(MessageBox)]
enum Message {
  Append(AppendMessage),
  Drop(String),
  Stop(NodeId),
  SingleStop(NodeId),
}

const SYNC_KEY: &str = "sync";

pub struct InterProcessCache {
  cache: Arc<Mutex<TtlCache<Key, Payload>>>,
  /// os-unique identifier to share state between processes
  identifier: String,
  node_id: NodeId,
  sender: ipmb::EndpointSender<Message>,
  receiver: Arc<Mutex<ipmb::EndpointReceiver<Message>>>,
  sync_job: Option<JoinHandle<()>>,
}

#[derive(Debug, Clone)]
pub struct Error {
  pub msg: String,
}

impl InterProcessCache {
  pub fn new(
    capacity: Option<usize>,
    identifier: &str,
    node_id: &str,
    security_token: Option<&str>,
  ) -> Result<Self, Error> {
    // TODO pass propper security token
    let options = ipmb::Options::new(identifier, label!(SYNC_KEY), security_token.unwrap_or(""));

    let conn = ipmb::join::<Message, Message>(options, None);
    if conn.is_err() {
      // multiple tries is built in so if we can't connect, we already tried our best
      return Result::Err(Error {
        msg: format!(
          "Unable to create interprocess cache: {}",
          conn.err().unwrap()
        ),
      });
    }
    let (sender, receiver) = conn.unwrap();

    let mut cache = InterProcessCache {
      cache: Arc::new(Mutex::new(TtlCache::new(
        capacity.unwrap_or(DEFAULT_CACHE_SIZE as usize),
      ))),
      identifier: identifier.to_owned(),
      node_id: node_id.to_owned(),
      sender,
      receiver: Arc::new(Mutex::new(receiver)),
      sync_job: None,
    };

    cache.sync_loop();

    Result::Ok(cache)
  }

  fn get_receiver(&self) -> Arc<Mutex<EndpointReceiver<Message>>> {
    self.receiver.clone()
  }

  /// syncing with others workers
  fn sync_loop(&mut self) -> bool {
    if self.sync_job.is_some() {
      println!("Sync loop is already running");
      return false;
    }
    let receiver = self.get_receiver();
    let node_id = self.node_id.clone();
    let cache = self.cache.clone();

    // TODO cancel token
    let sync_job = thread::spawn(move || {
      let mut receiver = receiver.lock().unwrap();

      println!("started loop {}", node_id);
      // TODO: handle receive error
      while let Ok(message) = receiver.recv(None) {
        match message.payload {
          Append(msg) => {
            println!("Append key: {}", msg.key);
            let mut cache_lock = cache.lock().unwrap();
            cache_lock.insert(
              msg.key,
              msg.payload,
              Duration::from_millis(msg.ttl.clone() as u64),
            );
          }
          Message::Drop(msg) => {
            println!("Drop key: \"{}\"", msg);
            let mut cache_lock = cache.lock().unwrap();
            cache_lock.remove(msg.as_str());
          }
          Message::Stop(received_node_id) => {
            println!("Stopped from {}", received_node_id);
            break;
          }
          Message::SingleStop(received_node_id) => {
            if received_node_id == node_id {
              println!("Stopped current node {}", received_node_id);
              break;
            } else {
              println!(
                "Got stop for another node {} (current: {})",
                received_node_id, node_id
              )
            }
          }
        }
      }
    });
    self.sync_job = Some(sync_job);
    true
  }

  fn teardown(&mut self, current_only: Option<bool>) -> Option<SendError> {
    if self.sync_job.is_none() {
      println!("Sync loop is not running yet");
      return None;
    }
    let mut msg = Message::Stop(self.node_id.clone());
    if current_only.unwrap_or(false) {
      msg = Message::SingleStop(self.node_id.clone())
    }

    let broadcast_msg = ipmb::Message::new(ipmb::Selector::multicast(SYNC_KEY), msg);
    let broadcast_result = self.sender.send(broadcast_msg);
    if broadcast_result.is_err() {
      let err = broadcast_result.err().unwrap();
      println!(
        "Failed to broadcast stop message current_only={}. Err: {}",
        current_only.clone().unwrap_or(false),
        err.to_string()
      );
      return Some(err);
    }
    // For now there can be no reason (except OS errors) to get err here
    // TODO: back waiting for teardown
    // self.sync_job.unwrap().join().unwrap();
    None
  }
}

impl Storage for InterProcessCache {
  fn get(&self, key: Key) -> Option<Payload> {
    let cache = self.cache.lock().unwrap();
    cache.get(&key).cloned()
  }

  fn set(&mut self, key: Key, value: Payload, ttl: Ttl) -> bool {
    let inserted = match self.cache.lock().unwrap().insert(
      key.clone(),
      value.clone(),
      Duration::from_millis(ttl.clone() as u64),
    ) {
      None => false,
      Some(_) => true,
    };

    let broadcast_msg = ipmb::Message::new(
      ipmb::Selector::multicast(SYNC_KEY),
      Message::Append(AppendMessage {
        key: key.clone(),
        payload: value,
        ttl,
      }),
    );
    // TODO retries
    let broadcast_result = self.sender.send(broadcast_msg);
    if broadcast_result.is_err() {
      println!(
        "Failed to broadcast message {}. Err: {}",
        key.clone(),
        broadcast_result.err().unwrap()
      )
    }

    inserted
  }
}

impl Drop for InterProcessCache {
  fn drop(&mut self) {
    self.teardown(Some(true));
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::string;
  use std::thread::sleep;

  fn _get_set(
    set_cache: &mut InterProcessCache,
    get_cache: &InterProcessCache,
    key: Key,
    value: string::String,
    expire: usize,
  ) {
    let _ = set_cache.set(key.clone(), value.clone(), expire);
    sleep(Duration::from_micros(500));
    assert_eq!(get_cache.get(key).unwrap(), value);
  }
  #[test]
  fn test_cache() {
    let mut cache1 = InterProcessCache::new(Some(100), "pepa", "node_1", None).unwrap();
    let mut cache2 = InterProcessCache::new(Some(100), "pepa", "node_2", None).unwrap();

    let big_string = "geko".to_string().repeat(1000);
    let expire = 10_usize.pow(6);

    for i in 1..400 {
      let key = (i / 10).to_string();
      let value = format!("{}{}", i, big_string);

      match i % 2 {
        0 => {
          _get_set(&mut cache1, &cache2, key, value, expire);
        }
        1 => {
          _get_set(&mut cache2, &cache1, key, value, expire);
        }
        _ => unreachable!(),
      }
    }
  }
}
