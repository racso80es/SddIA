//! FakeArtifactFs — BTreeMap in-memory.

use std::collections::BTreeMap;
use std::sync::Mutex;

use crate::ports::{ArtifactFsError, ArtifactFsPort};

#[derive(Debug, Default)]
pub struct FakeArtifactFs {
    files: Mutex<BTreeMap<String, String>>,
}

impl FakeArtifactFs {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn seed(&self, relative_path: &str, content: impl Into<String>) {
        let mut g = self.files.lock().expect("fake fs lock");
        g.insert(normalize(relative_path), content.into());
    }

    pub fn snapshot(&self) -> BTreeMap<String, String> {
        self.files.lock().expect("fake fs lock").clone()
    }
}

fn normalize(p: &str) -> String {
    p.trim().trim_start_matches("./").to_string()
}

impl ArtifactFsPort for FakeArtifactFs {
    fn read_text(&self, relative_path: &str) -> Result<String, ArtifactFsError> {
        let key = normalize(relative_path);
        let g = self.files.lock().expect("fake fs lock");
        g.get(&key)
            .cloned()
            .ok_or_else(|| ArtifactFsError::NotFound(key))
    }

    fn write_text(&self, relative_path: &str, content: &str) -> Result<(), ArtifactFsError> {
        let key = normalize(relative_path);
        let mut g = self.files.lock().expect("fake fs lock");
        g.insert(key, content.to_string());
        Ok(())
    }

    fn exists(&self, relative_path: &str) -> bool {
        let key = normalize(relative_path);
        self.files.lock().expect("fake fs lock").contains_key(&key)
    }
}
