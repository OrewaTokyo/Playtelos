use crate::domain::store::Store;
use std::{fs, path::PathBuf};

#[derive(Clone)]
pub struct Storage { file: PathBuf }

impl Storage {
    pub fn open(dir: PathBuf) -> Self {
        let _ = fs::create_dir_all(&dir);
        Self { file: dir.join("data.json") }
    }
    pub fn delete(&self) { let _ = fs::remove_file(&self.file); }
    pub fn load(&self) -> Store {
        fs::read(&self.file).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }
    pub fn save(&self, s: &Store) -> bool {
        serde_json::to_vec(s).ok().map(|b| fs::write(&self.file, b).is_ok()) == Some(true)
    }
}
