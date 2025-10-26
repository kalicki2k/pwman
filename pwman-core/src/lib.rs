use anyhow::{anyhow, Result};
use pwman_crypto::generate_key32;
use pwman_domain::{Aead, Kdf, KdfParams, VaultItem, VaultHeader, VaultRepository, VAULT_VERSION};
use serde_json;
use uuid::Uuid;
use zeroize::Zeroize;
use zeroize::Zeroizing;
const AD_VAULT_KEY: &[u8] = b"pwman|v1|vault_key";
const AD_ITEM: &[u8] = b"pwman|v1|item";

pub struct UseCases<R, C, K> {
    repo: R,
    aead: C,
    kdf: K,
}

impl<R, C, K> UseCases<R, C, K>
where
    R: VaultRepository,
    C: Aead,
    K: Kdf,
{
    pub fn new(repo: R, aead: C, kdf: K) -> Self {
        Self { repo, aead, kdf }
    }

    pub fn init_vault(&self, password: &str, kdf_params: KdfParams) -> Result<()> {
        if self.repo.load()?.is_some() {
            return Err(anyhow!("vault already exists (file present)"));
        }

        let master_key = self.kdf.derive(password, &kdf_params)?;
        let vault_key = generate_key32();
        let wrapped = self.aead.encrypt(&*master_key, &*vault_key, AD_VAULT_KEY)?;
        let header = VaultHeader { version: VAULT_VERSION, kdf: kdf_params };

        self.repo.save(&header, wrapped, &[])
    }

    pub fn add_item(&self, password: &str, mut item: VaultItem) -> Result<()> {
        let (header, wrapped, mut items) =
            self.repo.load()?.ok_or_else(|| anyhow!("vault not initialized"))?;

        ensure_supported_version(header.version)?;

        let master_key = self.kdf.derive(password, &header.kdf)?;
        let vk_plain = self.aead.decrypt(&*master_key, &wrapped, AD_VAULT_KEY)?;

        if vk_plain.len() != 32 {
            anyhow::bail!("invalid vault key length");
        }

        let mut vault_key = Zeroizing::new([0u8; 32]);
        (*vault_key).copy_from_slice(&vk_plain);

        if item.id == Uuid::nil() {
            item.id = Uuid::new_v4();
        }

        let mut pw_clear: String = std::mem::take(&mut item.password);

        #[derive(serde::Serialize)]
        struct ItemSer<'a> {
            id: Uuid,
            title: &'a str,
            username: &'a str,
            password: &'a str,
            #[serde(skip_serializing_if = "Option::is_none")]
            url: &'a Option<String>,
            #[serde(skip_serializing_if = "Option::is_none")]
            notes: &'a Option<String>,
        }

        let ser = ItemSer {
            id: item.id,
            title: &item.title,
            username: &item.username,
            password: &pw_clear,
            url: &item.url,
            notes: &item.notes,
        };

        let mut pt = serde_json::to_vec(&ser)?;

        let enc = self.aead.encrypt(&*vault_key, &pt, AD_ITEM)?;

        pt.zeroize();
        pw_clear.zeroize();

        items.push(enc);
        self.repo.save(&header, wrapped, &items)
    }

    pub fn delete_item(&self, password: &str, target: uuid::Uuid) -> Result<()> {
        let (header, wrapped, items) =
            self.repo.load()?.ok_or_else(|| anyhow!("vault not initialized"))?;

        ensure_supported_version(header.version)?;

        let master_key = self.kdf.derive(password, &header.kdf)?;
        let vk_plain = self.aead.decrypt(&*master_key, &wrapped, AD_VAULT_KEY)?;
        if vk_plain.len() != 32 {
            anyhow::bail!("invalid vault key length");
        }
        let mut vault_key = Zeroizing::new([0u8; 32]);
        (*vault_key).copy_from_slice(&vk_plain);

        let mut kept: Vec<pwman_domain::EncBlob> = Vec::with_capacity(items.len());
        let mut found = false;

        for blob in items {
            let pt = self.aead.decrypt(&*vault_key, &blob, AD_ITEM)?;
            let it: pwman_domain::VaultItem = serde_json::from_slice(&pt)?;
            if it.id == target {
                found = true;
            } else {
                kept.push(blob);
            }
        }

        if !found {
            return Err(anyhow!("not found"));
        }

        self.repo.save(&header, wrapped, &kept)
    }

    pub fn edit_item(&self, password: &str, updated: VaultItem) -> Result<()> {
        let (header, wrapped, items) =
            self.repo.load()?.ok_or_else(|| anyhow!("vault not initialized"))?;

        ensure_supported_version(header.version)?;

        // Vault-Key auspacken
        let master_key = self.kdf.derive(password, &header.kdf)?;
        let vk_plain = self.aead.decrypt(&*master_key, &wrapped, AD_VAULT_KEY)?;
        if vk_plain.len() != 32 {
            anyhow::bail!("invalid vault key length");
        }
        let mut vault_key = Zeroizing::new([0u8; 32]);
        (*vault_key).copy_from_slice(&vk_plain);

        // Items durchgehen: target ersetzen, Rest unverändert lassen
        let mut out = Vec::with_capacity(items.len());
        let mut found = false;

        for blob in items {
            let pt = self.aead.decrypt(&*vault_key, &blob, AD_ITEM)?;
            let it: VaultItem = serde_json::from_slice(&pt)?;
            if it.id == updated.id {
                // neu serialisieren + verschlüsseln
                #[derive(serde::Serialize)]
                struct ItemSer<'a> {
                    id: Uuid,
                    title: &'a str,
                    username: &'a str,
                    password: &'a str,
                    #[serde(skip_serializing_if = "Option::is_none")]
                    url: &'a Option<String>,
                    #[serde(skip_serializing_if = "Option::is_none")]
                    notes: &'a Option<String>,
                }
                let ser = ItemSer {
                    id: updated.id,
                    title: &updated.title,
                    username: &updated.username,
                    password: &updated.password,
                    url: &updated.url,
                    notes: &updated.notes,
                };
                let mut pt_new = serde_json::to_vec(&ser)?;
                let enc_new = self.aead.encrypt(&*vault_key, &pt_new, AD_ITEM)?;
                pt_new.zeroize();
                out.push(enc_new);
                found = true;
            } else {
                out.push(blob);
            }
        }

        if !found { return Err(anyhow!("not found")); }
        self.repo.save(&header, wrapped, &out)
    }

    pub fn list_items(&self, password: &str) -> Result<Vec<(Uuid, String)>> {
        let (header, wrapped, items) =
            self.repo.load()?.ok_or_else(|| anyhow!("vault not initialized"))?;

        ensure_supported_version(header.version)?;

        let master_key = self.kdf.derive(password, &header.kdf)?;
        let vk_plain = self.aead.decrypt(&*master_key, &wrapped, AD_VAULT_KEY)?;

        if vk_plain.len() != 32 {
            anyhow::bail!("invalid vault key length");
        }

        let mut vault_key = Zeroizing::new([0u8; 32]);
        (*vault_key).copy_from_slice(&vk_plain);

        let mut out = Vec::with_capacity(items.len());

        for blob in items {
            let pt = self.aead.decrypt(&*vault_key, &blob, AD_ITEM)?;
            let it: VaultItem = serde_json::from_slice(&pt)?;
            out.push((it.id, it.title));
        }
        Ok(out)
    }

    pub fn get_item(&self, password: &str, target: Uuid) -> Result<VaultItem> {
        let (header, wrapped, items) =
            self.repo.load()?.ok_or_else(|| anyhow!("vault not initialized"))?;

        ensure_supported_version(header.version)?;


        let master_key = self.kdf.derive(password, &header.kdf)?;
        let vk_plain = self.aead.decrypt(&*master_key, &wrapped, AD_VAULT_KEY)?;

        if vk_plain.len() != 32 {
            anyhow::bail!("invalid vault key length");
        }

        let mut vault_key = Zeroizing::new([0u8; 32]);
        (*vault_key).copy_from_slice(&vk_plain);

        for blob in items {
            let pt = self.aead.decrypt(&*vault_key, &blob, AD_ITEM)?;
            let it: VaultItem = serde_json::from_slice(&pt)?;
            if it.id == target {
                return Ok(it);
            }
        }
        Err(anyhow!("not found"))
    }

    pub fn change_master(&self, old_password: &str, new_password: &str, new_params: KdfParams) -> Result<()> {
        let (header_old, wrapped, items) =
            self.repo.load()?.ok_or_else(|| anyhow!("vault not initialized"))?;

        ensure_supported_version(header_old.version)?;

        let old_master = self.kdf.derive(old_password, &header_old.kdf)?;
        let vk_plain = self.aead.decrypt(&*old_master, &wrapped, AD_VAULT_KEY)?;
        if vk_plain.len() != 32 {
            anyhow::bail!("invalid vault key length");
        }

        let new_master = self.kdf.derive(new_password, &new_params)?;
        let new_wrapped = self.aead.encrypt(&*new_master, &vk_plain, AD_VAULT_KEY)?;

        let header_new = VaultHeader { version: VAULT_VERSION, kdf: new_params };
        self.repo.save(&header_new, new_wrapped, &items)
    }

}

fn ensure_supported_version(file_version: u32) -> Result<()> {
    if file_version > VAULT_VERSION {
        return Err(anyhow!("vault version {} is newer than supported {}", file_version, VAULT_VERSION));
    }
    // todo: file_version < VAULT_VERSION: ggf. später Migration einfügen
    Ok(())
}