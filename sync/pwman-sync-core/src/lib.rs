use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct EncryptedBlob(pub Vec<u8>);

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Op {
    Put {
        item_id: Uuid,
        data: EncryptedBlob,
    },
    Delete {
        item_id: Uuid,
    },
    Acl {
        member_id: Uuid,
        role: String,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Event {
    pub event_id: Uuid,
    pub vault_id: Uuid,
    /// Monotone Version (z. B. lokaler Zähler oder Lamport Clock).
    pub version: u64,
    pub ts: OffsetDateTime,
    pub by_user: Uuid,
    pub op: Op,
}

impl Event {
    pub fn new(vault_id: Uuid, version: u64, by_user: Uuid, op: Op) -> Self {
        Self {
            event_id: Uuid::new_v4(),
            vault_id,
            version,
            ts: OffsetDateTime::now_utc(),
            by_user,
            op,
        }
    }
}

/// Minimaler Fehlerrahmen.
#[derive(thiserror::Error, Debug)]
pub enum SyncError {
    #[error("inconsistent version: expected >= {expected}, got {got}")]
    InconsistentVersion { expected: u64, got: u64 },
    #[error("not found")]
    NotFound,
    #[error("serde error: {0}")]
    Serde(#[from] serde_json::Error),
}

/// Append-only Event-Log (lokal).
pub trait EventLog {
    fn append(&mut self, ev: Event) -> Result<(), SyncError>;
    fn read_since(&self, vault_id: Uuid, version_exclusive: u64) -> Vec<Event>;
    fn last_version(&self, vault_id: Uuid) -> u64;
}

/// Einfache In-Memory-Implementierung (für Start und Tests).
#[derive(Default)]
pub struct InMemoryLog {
    events: Vec<Event>,
}

impl EventLog for InMemoryLog {
    fn append(&mut self, ev: Event) -> Result<(), SyncError> {
        let expected = self.last_version(ev.vault_id);
        if ev.version <= expected {
            return Err(SyncError::InconsistentVersion {
                expected,
                got: ev.version,
            });
        }
        self.events.push(ev);
        Ok(())
    }

    fn read_since(&self, vault_id: Uuid, version_exclusive: u64) -> Vec<Event> {
        let mut out: Vec<Event> = self
            .events
            .iter()
            .filter(|e| e.vault_id == vault_id && e.version > version_exclusive)
            .cloned()
            .collect();
        out.sort_by_key(|e| e.version);
        out
    }

    fn last_version(&self, vault_id: Uuid) -> u64 {
        self.events
            .iter()
            .filter(|e| e.vault_id == vault_id)
            .map(|e| e.version)
            .max()
            .unwrap_or(0)
    }
}

/// Materialisierter Zustand eines Vaults nach Anwendung der Events.
#[derive(Default, Clone, Debug, PartialEq, Eq)]
pub struct VaultState {
    /// LWW-Register: Letzte Version gewinnt pro Item.
    items: HashMap<Uuid, (u64, EncryptedBlob)>,
    /// Tombstones, um Deletes bei Snapshots zu behalten.
    tombstones: HashMap<Uuid, u64>,
}

impl VaultState {
    pub fn apply(&mut self, ev: &Event) {
        match &ev.op {
            Op::Put { item_id, data } => {
                let entry = self.items.entry(*item_id).or_insert((0, EncryptedBlob(vec![])));
                if ev.version > entry.0 {
                    *entry = (ev.version, data.clone());
                }
                // Delete rückgängig machen, falls vorhanden und älter
                if let Some(ts_ver) = self.tombstones.get(item_id) {
                    if ev.version > *ts_ver {
                        self.tombstones.remove(item_id);
                    }
                }
            }
            Op::Delete { item_id } => {
                self.items.remove(item_id);
                self.tombstones.insert(*item_id, ev.version);
            }
            Op::Acl { .. } => {
                // Optional: ACLs separat halten
            }
        }
    }

    pub fn reduce<I: IntoIterator<Item = Event>>(&mut self, events: I) {
        let mut evs: Vec<Event> = events.into_iter().collect();
        evs.sort_by_key(|e| e.version);
        for ev in evs.iter() {
            self.apply(ev);
        }
    }

    /// Holen eines verschlüsselten Items (falls vorhanden).
    pub fn get(&self, item_id: &Uuid) -> Option<&EncryptedBlob> {
        self.items.get(item_id).map(|(_, blob)| blob)
    }

    /// Aktuelle Anzahl Items (ohne Tombstones).
    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lww_put_delete_put() {
        let vault = Uuid::new_v4();
        let user = Uuid::new_v4();
        let item = Uuid::new_v4();

        let mut log = InMemoryLog::default();

        // v1: Put
        log.append(Event::new(
            vault,
            1,
            user,
            Op::Put { item_id: item, data: EncryptedBlob(b"pw1".to_vec()) },
        )).unwrap();

        // v2: Delete
        log.append(Event::new(vault, 2, user, Op::Delete { item_id: item })).unwrap();

        // v3: Put (neu)
        log.append(Event::new(
            vault,
            3,
            user,
            Op::Put { item_id: item, data: EncryptedBlob(b"pw2".to_vec()) },
        )).unwrap();

        let mut state = VaultState::default();
        state.reduce(log.read_since(vault, 0));

        assert_eq!(state.len(), 1);
        assert_eq!(state.get(&item).unwrap().0, b"pw2".to_vec());
    }

    #[test]
    fn version_guard_rejects_duplicate_or_older() {
        let vault = Uuid::new_v4();
        let user = Uuid::new_v4();
        let item = Uuid::new_v4();
        let mut log = InMemoryLog::default();

        log.append(Event::new(
            vault,
            1,
            user,
            Op::Put { item_id: item, data: EncryptedBlob(b"x".to_vec()) },
        )).unwrap();

        let err = log.append(Event::new(
            vault,
            1,
            user,
            Op::Put { item_id: item, data: EncryptedBlob(b"y".to_vec()) },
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
