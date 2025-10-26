# 💾 pwman-storage — Persistenzschicht (Vault-Speicherung)

Das `pwman-storage`-Crate implementiert die **Datenspeicherung** für den Passwort-Manager `pwman`.  
Es ist die Schicht, die für das **Laden und Speichern** des verschlüsselten Tresors (`vault.json`) verantwortlich ist.

---

## 🧩 Aufgabenbereich

- Implementiert das Trait `VaultRepository` aus `pwman-domain`
- Speichert den Tresor als **JSON-Datei** auf dem lokalen Dateisystem
- Verwaltet Metadaten (`KdfParams`, `wrapped_vault_key`) und verschlüsselte Einträge (`EncBlob`)
- Führt **keine Kryptographie** selbst aus (diese liegt in `pwman-crypto`)

---

## ⚙️ Hauptkomponenten

### Struktur: `FileVault`

```rust
pub struct FileVault {
    pub path: PathBuf,
}
```

Implementiert das Trait `VaultRepository`:

```rust
impl VaultRepository for FileVault {
    fn load(&self) -> Result<Option<(KdfParams, EncBlob, Vec<EncBlob>)>>;
    fn save(&self, wrapped_vault_key: EncBlob, items: &[EncBlob]) -> Result<()>;
}
```

---

## 🧱 JSON-Vault-Struktur

Beispielinhalt einer gespeicherten Datei (`vault.json`):

```json
{
  "meta": {
    "version": 1,
    "kdf": {
      "m_cost_kib": 262144,
      "t_cost": 3,
      "p_cost": 1,
      "salt_b64": "base64..."
    },
    "wrapped_vault_key": {
      "nonce_b64": "base64...",
      "ciphertext_b64": "base64..."
    }
  },
  "items": [
    {
      "nonce_b64": "base64...",
      "ciphertext_b64": "base64..."
    }
  ]
}
```

- **meta.kdf** – beschreibt die KDF-Parameter (Argon2id)
- **meta.wrapped_vault_key** – enthält den mit Master-Key verschlüsselten Vault-Key
- **items** – Liste verschlüsselter Passwort-Einträge

---

## 🧠 Funktionsweise

### 1️⃣ Vault-Initialisierung
Beim **Init** erstellt `pwman-core` den Tresor:
- generiert `Vault-Key` (zufällig)
- verschlüsselt ihn mit Master-Key (`wrapped_vault_key`)
- schreibt die JSON-Datei

### 2️⃣ Vault-Laden
Beim **Start (load)** liest `FileVault`:
- parst die JSON-Datei
- gibt `KdfParams`, `wrapped_vault_key` und `items` an `pwman-core` zurück

### 3️⃣ Vault-Speichern
Beim **Speichern (save)**:
- serialisiert `VaultFile` als JSON
- schreibt sie atomar auf Platte (keine Teilzustände)

---

## 📁 Speicherort

Standardmäßig speichert `pwman-cli` die Datei hier:

```
~/.config/pwman/vault.json
```

Oder mit explizitem Pfad:

```bash
pwman --vault ./mein_tresor.json init
```

---

## 🧰 Abhängigkeiten

| Crate | Zweck |
|-------|--------|
| `serde`, `serde_json` | (De-)Serialisierung von JSON |
| `anyhow` | Fehlerbehandlung |
| `dirs` | Ermittlung von Konfigurationspfaden |
| `pwman-domain` | Gemeinsame Traits & Strukturen |

---

## 💡 Erweiterungsideen

- 🧱 Unterstützung für alternative Backends (z. B. SQLite, Sled, Postgres)  
- 🧩 Automatische Backups beim Schreiben  
- 🧮 Versionierung des Vault-Formats  
- 🔒 Integration von OS-Level-Verschlüsselung (z. B. macOS Keychain, GNOME Secrets)  

---

## 🧪 Beispielverwendung

```rust
use pwman_storage::FileVault;
use pwman_domain::{VaultRepository, EncBlob};
use std::path::PathBuf;

let repo = FileVault { path: PathBuf::from("vault.json") };
if let Some((wrapped, items)) = repo.load()? {
    println!("Vault geladen: {} Items", items.len());
} else {
    println!("Neuer Vault wird erstellt.");
}
```

---

## 📜 Lizenz

MIT License — frei verwendbar, modifizierbar und erweiterbar.
