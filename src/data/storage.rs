use super::vault;
use crate::domain::store::Store;
use std::{fs, path::PathBuf};

const SEALED: &[u8] = b"PTS1";

#[derive(Clone)]
pub struct Storage { file: PathBuf }

impl Storage {
    pub fn open(dir: PathBuf) -> Self {
        let _ = fs::create_dir_all(&dir);
        Self { file: dir.join("data.json") }
    }

    /// Returns the saved data, and true if a sealed file failed to open.
    pub fn load(&self) -> (Store, bool) {
        let Ok(bytes) = fs::read(&self.file) else { return Default::default() };
        if let Some(body) = bytes.strip_prefix(SEALED) {
            match vault::open(body).and_then(|b| serde_json::from_slice(&b).ok()) {
                Some(store) => (store, false),
                None => {
                    let _ = fs::rename(&self.file, self.file.with_extension("bad"));
                    (Store::default(), true)
                }
            }
        } else {
            // A file from an older version: read it once, then seal it.
            let old: Option<Store> = serde_json::from_slice(&bytes).ok();
            if let Some(s) = &old { self.save(s); }
            (old.unwrap_or_default(), false)
        }
    }

    // Never falls back to plain text: if sealing fails, nothing is written.
    pub fn save(&self, s: &Store) -> bool {
        let Some(body) = serde_json::to_vec(s).ok().and_then(|b| vault::seal(&b)) else { return false };
        let tmp = self.file.with_extension("tmp");
        fs::write(&tmp, [SEALED, &body].concat()).and_then(|_| fs::rename(&tmp, &self.file)).is_ok()
    }

    pub fn delete(&self) {
        let _ = fs::remove_file(&self.file);
        let _ = fs::remove_file(self.file.with_extension("bad"));
    }
}
