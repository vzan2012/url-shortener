use std::collections::HashMap;
use std::sync::Mutex;

pub struct UrlCache {
    map: Mutex<HashMap<String, String>>,
}

impl UrlCache {
    pub fn new() -> Self {
        UrlCache {
            map: Mutex::new(HashMap::new()),
        }
    }

    pub fn get(&self, code: &str) -> Option<String> {
        self.map.lock().unwrap().get(code).cloned()
    }

    pub fn insert(&self, code: String, url: String) {
        self.map.lock().unwrap().insert(code, url);
    }
}
