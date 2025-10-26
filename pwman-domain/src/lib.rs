use serde::{Serialize, Deserialize};
use uuid::Uuid;
use anyhow::Result;
use zeroize::Zeroizing;

pub const VAULT_VERSION: u32 = 1;

// ----- Traits -----

pub trait Aead {
    fn encrypt(&self, key: &[u8; 32], plaintext: &[u8], ad: &[u8]) -> Result<EncBlob>;
    fn decrypt(&self, key: &[u8; 32], blob: &EncBlob, ad: &[u8]) -> Result<Vec<u8>>;
}

pub trait Kdf {
    fn derive(&self, password: &str, params: &KdfParams) -> Result<Zeroizing<[u8; 32]>>;
}

pub trait VaultRepository {
    fn load(&self) -> Result<Option<(VaultHeader, EncBlob, Vec<EncBlob>)>>;
    fn save(&self, header: &VaultHeader, wrapped_vault_key: EncBlob, items: &[EncBlob]) -> Result<()>;
}

// ----- Models -----

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct EncBlob {
    pub nonce_b64: String,
    pub ciphertext_b64: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct KdfParams {
    pub m_cost_kib: u32,
    pub t_cost: u32,
    pub p_cost: u32,
    pub salt_b64: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct VaultHeader {
    pub version: u32,
    pub kdf: KdfParams,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct VaultItem {
    pub id: Uuid,
    pub title: String,
    pub username: String,
    pub password: String,
    pub url: Option<String>,
    pub notes: Option<String>,
}
