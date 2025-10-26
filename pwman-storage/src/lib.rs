use anyhow::{Context, Result};
use pwman_domain::{EncBlob, KdfParams, VaultHeader, VaultRepository};
use serde::{Deserialize, Serialize};
use std::{fs, io::Write, path::PathBuf};

#[derive(Serialize, Deserialize)]
struct VaultMeta {
    version: u32,
    kdf: KdfParams,
    wrapped_vault_key: EncBlob,
}

#[derive(Serialize, Deserialize)]
struct VaultOnDisk {
    meta: VaultMeta,
    items: Vec<EncBlob>,
}

pub struct FileVault {
    pub path: PathBuf,
}

impl VaultRepository for FileVault {
    fn load(&self) -> Result<Option<(VaultHeader, EncBlob, Vec<EncBlob>)>> {
        if !self.path.exists() {
            return Ok(None);
        }
        let data = fs::read(&self.path).with_context(|| "failed to read vault file")?;
        let v: VaultOnDisk = serde_json::from_slice(&data).with_context(|| "failed to parse JSON")?;

        // Header bauen
        let header = VaultHeader {
            version: v.meta.version,
            kdf: v.meta.kdf,
        };

        Ok(Some((header, v.meta.wrapped_vault_key, v.items)))
    }

    fn save(&self, header: &VaultHeader, wrapped_vault_key: EncBlob, items: &[EncBlob]) -> Result<()> {
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir).ok();
        }

        let json = VaultOnDisk {
            meta: VaultMeta {
                version: header.version,
                kdf: header.kdf.clone(),
                wrapped_vault_key,
            },
            items: items.to_vec(),
        };

        let bytes = serde_json::to_vec_pretty(&json)?;

        let tmp = self.path.with_extension("tmp");
        {
            let mut f = fs::File::create(&tmp).with_context(|| "failed to create temp file")?;
            f.write_all(&bytes)?;
            f.sync_all().ok(); // best effort
        }
        fs::rename(&tmp, &self.path).with_context(|| "failed to replace vault file")?;
        Ok(())
    }
}
