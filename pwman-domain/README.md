# 🧩 pwman-domain — Domänenmodell & Schnittstellen

Das `pwman-domain`-Crate definiert die **zentralen Datentypen und Abstraktionen (Traits)** für den Passwort-Manager `pwman`.  
Alle anderen Crates (`core`, `crypto`, `storage`, `cli`) hängen **nur von diesem** Modul ab.

---

## 🎯 Ziel

Dieses Crate stellt sicher, dass:

- keine Schicht Wissen über Implementierungsdetails hat  
- die Kryptographie, Speicherung und Logik **austauschbar** bleiben  
- die Business-Logik (`pwman-core`) mit klaren Interfaces arbeitet  

Dadurch bleibt `pwman` **modular, testbar und erweiterbar**.

---

## ⚙️ Inhalt der `lib.rs`

### 🔐 Trait `Aead` - Authenticated Encryption

Definiert die Schnittstelle für AEAD-Algorithmen:

```rust
pub trait Aead {
    fn encrypt(&self, key: &[u8; 32], plaintext: &[u8], ad: &[u8]) -> anyhow::Result<EncBlob>;
    fn decrypt(&self, key: &[u8; 32], blob: &EncBlob, ad: &[u8]) -> anyhow::Result<Vec<u8>>;
}
```

Implementierung:
- `pwman-crypto::XChaChaAead` (XChaCha20-Poly1305)

---

### 🧮 Trait `Kdf` - Key Derivation Function

Abstraktion für die passwortbasierte Schlüsselableitung:

```rust
pub trait Kdf {
    fn derive(&self, password: &str, params: &KdfParams) -> anyhow::Result<[u8; 32]>;
}
```

Implementierung:
- `pwman-crypto::Argon2Kdf` (Argon2id)

---

### 💾 Trait `VaultRepository` - Speicherinterface

Abstraktion für das Laden und Speichern des Vaults:

```rust
pub trait VaultRepository {
    fn load(&self) -> anyhow::Result<Option<(KdfParams, EncBlob, Vec<EncBlob>)>>;
    fn save(&self, wrapped_vault_key: EncBlob, items: &[EncBlob]) -> anyhow::Result<()>;
}
```

Implementierung:
- `pwman-storage::FileVault` (JSON-Datei im lokalen Dateisystem)

---

## 🧱 Datenstrukturen

### `EncBlob`
Repräsentiert ein verschlüsseltes Datenobjekt.

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncBlob {
    pub nonce_b64: String,
    pub ciphertext_b64: String,
}
```

---

### `KdfParams`
Parameter für die Argon2-Schlüsselableitung.

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KdfParams {
    pub m_cost_kib: u32,
    pub t_cost: u32,
    pub p_cost: u32,
    pub salt_b64: String,
}
```

---

### `VaultItem`
Ein Klartext-Eintrag im Tresor.

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultItem {
    pub id: Uuid,
    pub title: String,
    pub username: String,
    pub password: String,
    pub url: Option<String>,
    pub notes: Option<String>,
}
```

---

## 🔗 Beziehungsübersicht

```
pwman-cli     → nutzt pwman-core
pwman-core    → importiert Traits & Typen aus pwman-domain
pwman-crypto  → implementiert Aead + Kdf
pwman-storage → implementiert VaultRepository
```

---

## 🧰 Abhängigkeiten

| Crate | Zweck |
|-------|--------|
| `serde`, `serde_json` | Serialisierung |
| `uuid` | Eindeutige IDs für Items |
| `anyhow` | Fehlerbehandlung |

---

## 💡 Erweiterungsideen

- 🔄 `VaultMeta` Struktur (Versionierung, Migration, Timestamp)
- 🧱 Eigene Fehler-Enums statt `anyhow`
- 🧩 Trennung in `traits/` und `models/` Module bei wachsendem Umfang
- 🧪 In-Memory-Repository für Tests

---

## 📜 Lizenz

MIT License — frei verwendbar, modifizierbar und erweiterbar.
