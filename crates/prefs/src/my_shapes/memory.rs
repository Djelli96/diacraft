//! The store of a run with no profile and of the tests: My Shapes kept in memory until the program ends.

use std::collections::BTreeMap;
use std::sync::Mutex;

use super::{KeptIn, MyShapesError, MyShapesFile, MyShapesName, MyShapesStore, order};

/// The most files the memory store holds.
pub const MEMORY_FILES: usize = 1_024;

/// The most bytes the memory store holds in all.
pub const MEMORY_FILE_BYTES: u64 = 64 << 20;

/// My Shapes in memory: the files by name, within [`MEMORY_FILES`] files and [`MEMORY_FILE_BYTES`] bytes. A program that keeps no profile uses it, and a test gives its own.
#[derive(Debug, Default)]
pub struct MemoryStore {
    files: Mutex<BTreeMap<String, Vec<u8>>>,
}

impl MemoryStore {
    /// A store with no file.
    pub fn new() -> MemoryStore {
        MemoryStore::default()
    }

    fn held(&self) -> Result<std::sync::MutexGuard<'_, BTreeMap<String, Vec<u8>>>, MyShapesError> {
        self.files.lock().map_err(|_| MyShapesError::Failed("My Shapes in memory could not be reached".to_owned()))
    }
}

impl MyShapesStore for MemoryStore {
    fn list(&self) -> Result<Vec<MyShapesFile>, MyShapesError> {
        let held = self.held()?;
        let mut files: Vec<MyShapesFile> = held
            .iter()
            .filter_map(|(name, bytes)| {
                Some(MyShapesFile { name: MyShapesName::parse(name).ok()?, bytes: u64::try_from(bytes.len()).unwrap_or(u64::MAX) })
            })
            .collect();
        order(&mut files);
        Ok(files)
    }

    fn read(&self, name: &MyShapesName, limit: u64) -> Result<Option<Vec<u8>>, MyShapesError> {
        let held = self.held()?;
        let Some(bytes) = held.get(name.as_str()) else { return Ok(None) };
        if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > limit {
            return Err(MyShapesError::TooLarge { limit });
        }
        Ok(Some(bytes.clone()))
    }

    fn write(&self, name: &MyShapesName, bytes: &[u8]) -> Result<(), MyShapesError> {
        let mut held = self.held()?;
        let replaced = held.get(name.as_str()).map(Vec::len);
        if replaced.is_none() && held.len() >= MEMORY_FILES {
            return Err(MyShapesError::Refused(format!("My Shapes in memory holds {MEMORY_FILES} files, the most it may: nothing was saved.")));
        }
        let others = held.values().map(|file| u64::try_from(file.len()).unwrap_or(u64::MAX)).fold(0_u64, u64::saturating_add);
        let after = others
            .saturating_sub(u64::try_from(replaced.unwrap_or(0)).unwrap_or(u64::MAX))
            .saturating_add(u64::try_from(bytes.len()).unwrap_or(u64::MAX));
        if after > MEMORY_FILE_BYTES {
            return Err(MyShapesError::Refused(format!(
                "My Shapes in memory holds {} MiB, the most it may: nothing was saved.",
                MEMORY_FILE_BYTES >> 20
            )));
        }
        held.insert(name.as_str().to_owned(), bytes.to_vec());
        Ok(())
    }

    fn kept_in(&self) -> KeptIn {
        KeptIn::Memory
    }
}
