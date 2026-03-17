use std::collections::HashMap;
use std::{clone, option, string};
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::time::{Duration, Instant};

use crate::database::data_structure::{RList, RSets};

#[derive(Clone)]

pub struct Database {
    pub data: Arc<RwLock<HashMap<String, String>>>,
    pub expirations: Arc<RwLock<HashMap<String, Instant>>>,
    pub lists: Arc<RwLock<HashMap<String, RList>>>,
    pub sets: Arc<RwLock<HashMap<String, RSets>>>,
}

impl Database {
    pub fn new() -> Self {
        Database {
            data: Arc::new(RwLock::new(HashMap::new())),
            expirations: Arc::new(RwLock::new(HashMap::new())),
            lists: Arc::new(RwLock::new(HashMap::new())),
            sets: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn set(&self, key: String, value: String, ttl: Option<u64> ){
        let mut db_map= self.data.write().await;
        db_map.insert(key.clone(), value);
        
        if let Some(sec) = ttl {
            let expiry_time = Instant::now() + Duration::from_secs(sec);
            let mut expirations = self.expirations.write().await;
            expirations.insert(key, expiry_time);
        }
    }

    pub async fn get(&self, key: &str) -> Option<String> {
        if self.is_expired(key).await{
            self.delete(key).await;
            return None;
        }

        let db_map = self.data.read().await ;
        db_map.get(key).cloned()
    }

    pub async fn is_expired(&self, key: &str) -> bool {
        let expirations = self.expirations.read().await;
        if let Some(expiration) = expirations.get(key) {
            return *expiration < Instant::now();
        }
        false
    }

    pub async fn delete(&self, key: &str) -> bool {
        let mut db_map = self.data.write().await;
        let mut expirations = self.expirations.write().await;
        if db_map.remove(key).is_some() {
            expirations.remove(key);
            return true;
        }
        false
    }

    //List operations
    pub async fn lpush(&self, key: String, value: String) {
        let mut lists = self.lists.write().await;
        let list = lists.entry(key).or_insert_with(RList::new);
        list.lpush(value);
    }    

     pub async fn rpush(&self, key: String, value: String) {
         let mut lists = self.lists.write().await;
         let list = lists.entry(key).or_insert_with(RList::new);
         list.rpush(value);
     }

     pub async fn lpop(&self, key: String) -> Option<String> {
         let mut lists = self.lists.write().await;
         if let Some(list) = lists.get_mut(&key) {
             return list.lpop();
         }
         None
     }

     pub async fn rpop(&self, key: String) -> Option<String> {
         let mut lists = self.lists.write().await;
         if let Some(list) = lists.get_mut(&key) {
             return list.rpop();
         }
         None
     }

        pub async fn lrange(&self, key: String, start: usize, end: usize) -> Vec<String> {
            let lists = self.lists.read().await;
            if let Some(list) = lists.get(&key) {
                return list.lrange(start, end);
            }
            Vec::new()
        }


    // Set operations
    pub async fn sadd(&self, key: String, value: String) -> bool {
        let mut sets = self.sets.write().await;
        let set = sets.entry(key).or_insert_with(RSets::new);
        set.sadd(value)
    }

    pub async fn srem(&self, key: String, value: &str) -> bool {
        let mut sets = self.sets.write().await;
        if let Some(set) = sets.get_mut(&key) {
            return set.srem(value);
        }
        else {
            return false;
        }
    }

     pub async fn smembers(&self, key: String) -> Option<Vec<String>> {
         let sets = self.sets.read().await;
         if let Some(set) = sets.get(&key) {
             return Some(set.smembers());
         }
         else {
            return None;    
         }
     }

     pub async fn sismember(&self, key: String, value: &str) -> bool {
         let sets = self.sets.read().await;
         if let Some(set) = sets.get(&key) {
             return set.sismember(value);
         }
         else {
            return false;
         }
     }

}