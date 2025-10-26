use pwman_sync_core::{Event, EventLog, SyncError};
use std::{
    fs::{self, File, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
};
use uuid::Uuid;

#[derive(Clone, Debug)]
pub struct FileEventLog {
    base_dir: PathBuf,
}

impl FileEventLog {
    pub fn new<P: Into<PathBuf>>(base_dir: P) -> Self {
        Self { base_dir: base_dir.into() }
    }

    fn vault_dir(&self, vault_id: Uuid) -> PathBuf {
        self.base_dir.join(format!("vault_{}", vault_id))
    }

    fn version_filename(version: u64) -> String {
        format!("{version:010}.json")
    }

    fn version_from_filename(name: &str) -> Option<u64> {
        let stem = name.strip_suffix(".json")?;
        stem.parse::<u64>().ok()
    }

    fn ensure_vault_dir(&self, vault_id: Uuid) -> std::io::Result<()> {
        fs::create_dir_all(self.vault_dir(vault_id))
    }

    fn event_path(&self, vault_id: Uuid, version: u64) -> PathBuf {
        self.vault_dir(vault_id).join(Self::version_filename(version))
    }

    fn tmp_path(final_path: &Path) -> PathBuf {
        final_path.with_extension("json.tmp")
    }

    fn fsync_dir(path: &Path) -> std::io::Result<()> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            let dir = path.parent().unwrap_or_else(|| Path::new("."));
            let f = OpenOptions::new().read(true).custom_flags(libc::O_DIRECTORY).open(dir)?;
            f.sync_all()
        }
        #[cfg(not(unix))]
        {
            Ok(())
        }
    }
}

impl EventLog for FileEventLog {
    fn append(&mut self, ev: Event) -> Result<(), SyncError> {
        self.ensure_vault_dir(ev.vault_id)
            .map_err(|_| SyncError::NotFound)?;

        let expected = self.last_version(ev.vault_id);
        if ev.version <= expected {
            return Err(SyncError::InconsistentVersion { expected, got: ev.version });
        }

        let final_path = self.event_path(ev.vault_id, ev.version);
        let tmp_path = Self::tmp_path(&final_path);

        let json = serde_json::to_vec(&ev)?;

        {
            let mut f = File::create(&tmp_path)
                .map_err(|_| SyncError::NotFound)?;
            f.write_all(&json)
                .map_err(|_| SyncError::NotFound)?;
            f.sync_all()
                .map_err(|_| SyncError::NotFound)?;
        }

        fs::rename(&tmp_path, &final_path)
            .map_err(|_| SyncError::NotFound)?;

        let _ = Self::fsync_dir(&final_path);

        Ok(())
    }

    fn read_since(&self, vault_id: Uuid, version_exclusive: u64) -> Vec<Event> {
        let dir = self.vault_dir(vault_id);
        let mut out = Vec::<(u64, Event)>::new();

        if let Ok(entries) = fs::read_dir(dir) {
            for ent in entries.flatten() {
                let path = ent.path();
                if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
                    if let Some(ver) = Self::version_from_filename(name) {
                        if ver > version_exclusive {
                            if let Ok(bytes) = fs::read(&path) {
                                if let Ok(ev) = serde_json::from_slice::<Event>(&bytes) {
                                    out.push((ver, ev));
                                }
                            }
                        }
                    }
                }
            }
        }

        out.sort_by_key(|(ver, _)| *ver);
        out.into_iter().map(|(_, ev)| ev).collect()
    }

    fn last_version(&self, vault_id: Uuid) -> u64 {
        let dir = self.vault_dir(vault_id);
        let mut maxv = 0u64;
        if let Ok(entries) = fs::read_dir(dir) {
            for ent in entries.flatten() {
                if let Some(name) = ent.file_name().to_str() {
                    if let Some(v) = Self::version_from_filename(name) {
                        if v > maxv {
                            maxv = v;
                        }
                    }
                }
            }
        }
        maxv
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pwman_sync_core::{Event, Op, EncryptedBlob, EventLog};
    use tempfile::tempdir;

    #[test]
    fn filelog_append_and_read_since() {
        let tmp = tempdir().unwrap();
        let base = tmp.path();
        let mut log = FileEventLog::new(base);

        let vault = Uuid::new_v4();
        let user = Uuid::new_v4();
        let item = Uuid::new_v4();

        log.append(Event::new(
            vault, 1, user,
            Op::Put { item_id: item, data: EncryptedBlob(b"pw1".to_vec()) }
        )).unwrap();

        log.append(Event::new(
            vault, 2, user,
            Op::Delete { item_id: item }
        )).unwrap();

        log.append(Event::new(
            vault, 3, user,
            Op::Put { item_id: item, data: EncryptedBlob(b"pw2".to_vec()) }
        )).unwrap();

        assert_eq!(log.last_version(vault), 3);

        let events = log.read_since(vault, 0);
        assert_eq!(events.len(), 3);
        assert!(matches!(events[0].op, Op::Put { .. }));
        assert!(matches!(events[1].op, Op::Delete { .. }));
        assert!(matches!(events[2].op, Op::Put { .. }));
    }

    #[test]
    fn filelog_version_guard() {
        let tmp = tempdir().unwrap();
        let base = tmp.path();
        let mut log = FileEventLog::new(base);

        let vault = Uuid::new_v4();
        let user = Uuid::new_v4();
        let item = Uuid::new_v4();

        log.append(Event::new(
            vault, 1, user,
            Op::Put { item_id: item, data: EncryptedBlob(b"x".to_vec()) }
        )).unwrap();

        let err = log.append(Event::new(
            vault, 1, user,
            Op::Put { item_id: item, data: EncryptedBlob(b"y".to_vec()) }
        )).unwrap_err();

        match err {
            SyncError::InconsistentVersion { expected, got } => {
                assert_eq!(expected, 1);
                assert_eq!(got, 1);
            }
            _ => panic!("unexpected error"),
        }
    }
}
