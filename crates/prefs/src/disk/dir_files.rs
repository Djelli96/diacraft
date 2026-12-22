
use craft_atomic::{NewFilePermissions, WriteOptions};

/// The files beside `config.toml`, in `<config>/proofing/<folder>/`.
    }
}

impl FileHost for DirFiles {
    fn read(&self, file: &FileName, limit: usize) -> Result<Option<Vec<u8>>, PrefsError> {
        let path = self.path(file);
        let too_big = || PrefsError::Refused(format!("{} is more than {limit} bytes", shown(&file.key(), 80)));
        match fs::metadata(&path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(PrefsError::io(&file.key(), &e)),
            // A folder, a device or a pipe is not a file of ours, and a pipe would block the open.
            Ok(meta) if !meta.is_file() => return Err(PrefsError::Refused(format!("{} is not a regular file", shown(&file.key(), 80)))),
            Ok(meta) if meta.len() > limit as u64 => return Err(too_big()),
            Ok(_) => {}
        }
        let opened = fs::File::open(&path).map_err(|e| PrefsError::io(&file.key(), &e))?;
        let mut bytes = Vec::new();
        opened.take(limit as u64 + 1).read_to_end(&mut bytes).map_err(|e| PrefsError::io(&file.key(), &e))?;
        if bytes.len() > limit { Err(too_big()) } else { Ok(Some(bytes)) }
    }

    fn write(&self, file: &FileName, bytes: &[u8]) -> Result<(), PrefsError> {
        let path = self.path(file);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| PrefsError::io(&file.key(), &e))?;
        }
            .map_err(|e| PrefsError::io(&file.key(), &e))
    }

    fn remove(&self, file: &FileName) -> Result<bool, PrefsError> {
        match fs::remove_file(self.path(file)) {
            Ok(()) => Ok(true),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(PrefsError::io(&file.key(), &e)),
        }
    }

    fn list(&self, kind: FileKind) -> Result<Vec<FileName>, PrefsError> {
        Ok(names)
    }

    fn update(&self, file: &FileName, change: &mut dyn FnMut(Option<Vec<u8>>) -> Result<Edit, PrefsError>) -> Result<(), PrefsError> {
        fs::create_dir_all(&self.root).map_err(|e| PrefsError::io(PROOFING_DIR, &e))?;
        let _lock = Lock::take(&self.root.join(".lock"))?;
        let old = self.read(file, file.kind().max_bytes())?;
        apply(self, file, change(old)?)
    }
}

