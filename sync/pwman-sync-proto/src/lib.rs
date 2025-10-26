use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

pub const API_VERSION: &str = "v1";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct EncBlob(#[serde(with = "serde_bytes")] pub Vec<u8>);

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum WireOp {
    Put { item_id: Uuid, data: EncBlob },
    Delete { item_id: Uuid },
    #[serde(other)]
    Unknown,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct WireEvent {
    pub event_id: Uuid,
    pub vault_id: Uuid,
    pub version: u64,
    pub ts: OffsetDateTime,
    pub by_user: Uuid,
    pub op: WireOp,
}

/// ---- Pull (Delta lesen) ----

/// GET /v1/vaults/{vault_id}/events?since=...&limit=...
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PullQuery {
    /// Exklusiv: alle Events mit version > since
    pub since: u64,
    /// Optionales Limit (Server kann kleiner liefern)
    pub limit: Option<u32>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PullResponse {
    pub api_version: String,
    pub vault_id: Uuid,
    pub events: Vec<WireEvent>,
    /// Höchste Version, die der Server kennt (für Info/Progress)
    pub server_last: u64,
    /// true, wenn weitere Events vorhanden sind (für Pagination)
    pub has_more: bool,
}

/// ---- Push (Delta schreiben) ----

/// POST /v1/vaults/{vault_id}/events  (JSON-Body)
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PushRequest {
    pub api_version: String,
    pub vault_id: Uuid,
    pub events: Vec<WireEvent>,
    /// Optional: idempotency Key, damit Retries keine Duplikate erzeugen
    pub idempotency_key: Option<Uuid>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PushResponse {
    pub accepted_up_to: u64, // letzte akzeptierte Version
}

/// ---- Fehler ----

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ApiErrorKind {
    Unauthorized,
    Forbidden,
    BadRequest,
    Conflict,      // z. B. Version <= expected
    TooMany,       // rate limit / payload too large
    Internal,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ApiError {
    pub kind: ApiErrorKind,
    pub message: String,
}

impl PullResponse {
    pub fn new(vault_id: Uuid, events: Vec<WireEvent>, server_last: u64, has_more: bool) -> Self {
        Self { api_version: API_VERSION.to_string(), vault_id, events, server_last, has_more }
    }
}

impl PushRequest {
    pub fn new(vault_id: Uuid, events: Vec<WireEvent>) -> Self {
        Self { api_version: API_VERSION.to_string(), vault_id, events, idempotency_key: None }
    }
}

/// ---- (optional) Konvertierung zu/von core-Types ----
#[cfg(feature = "core-convert")]
pub mod convert {
    use super::*;
    use pwman_sync_core as core;

    impl From<core::EncryptedBlob> for EncBlob {
        fn from(b: core::EncryptedBlob) -> Self { EncBlob(b.0) }
    }
    impl From<EncBlob> for core::EncryptedBlob {
        fn from(b: EncBlob) -> Self { core::EncryptedBlob(b.0) }
    }

    impl From<core::Op> for WireOp {
        fn from(op: core::Op) -> Self {
            match op {
                core::Op::Put { item_id, data } => WireOp::Put { item_id, data: EncBlob(data.0) },
                core::Op::Delete { item_id } => WireOp::Delete { item_id },
                core::Op::Acl { .. } => WireOp::Unknown, // ACLs nicht über Wire senden (separat)
            }
        }
    }
    impl From<WireOp> for core::Op {
        fn from(op: WireOp) -> Self {
            match op {
                WireOp::Put { item_id, data } => core::Op::Put { item_id, data: data.into() },
                WireOp::Delete { item_id } => core::Op::Delete { item_id },
                WireOp::Unknown => core::Op::Acl { member_id: Uuid::nil(), role: "ignored".into() },
            }
        }
    }

    impl From<core::Event> for WireEvent {
        fn from(e: core::Event) -> Self {
            Self {
                event_id: e.event_id, vault_id: e.vault_id, version: e.version,
                ts: e.ts, by_user: e.by_user, op: e.op.into(),
            }
        }
    }
    impl From<WireEvent> for core::Event {
        fn from(e: WireEvent) -> Self {
            Self {
                event_id: e.event_id, vault_id: e.vault_id, version: e.version,
                ts: e.ts, by_user: e.by_user, op: e.op.into(),
            }
        }
    }
}
