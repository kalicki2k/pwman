# 🧠 pwman-core — Business-Logik & UseCases

Das `pwman-core`-Crate bildet die **zentrale Anwendungslogik** des Passwort-Managers `pwman`.  
Es implementiert die Kernfunktionen (UseCases) – also den funktionalen Kern der Anwendung – völlig unabhängig von der Benutzeroberfläche oder der konkreten Kryptographie.

---

## 🎯 Ziel

Der `core`-Layer konzentriert sich auf **Abläufe, Regeln und Datenflüsse**, nicht auf technische Details.  
Er nutzt Schnittstellen (Traits) aus `pwman-domain`, um Abhängigkeiten zu abstrahieren.

### Verantwortlichkeiten

- Orchestriert das Zusammenspiel von KDF, AEAD und Storage  
- Verwaltet die Lebenszyklen der Vaults und Einträge  
- Führt kryptographische Operationen über abstrahierte Interfaces aus  
- Löscht sensible Schlüssel mit **Zeroize** nach Verwendung

---

## 🧱 Architektur

```
+-------------------+
| pwman-cli (UI)    |
| ----------------- |
| CLI-Eingaben,     |
| Passwortprompt    |
+-------------------+
         │
         ▼
+-------------------+
| pwman-core        |
| ----------------- |
| UseCases:         |
| - init_vault()    |
| - add_item()      |
| - list_items()    |
| - get_item()      |
| - change_master() |
+-------------------+
         │
         ▼
+-------------------+
| pwman-domain      |
| (Traits + Modelle)|
+-------------------+
         │
         ├── pwman-crypto   → AEAD / Argon2id
         └── pwman-storage  → JSON-Repository
```

---

## 🧩 Hauptkomponenten

### `UseCases`
Zentrale Logik des Passwort-Managers.

```rust
pub struct UseCases<R, C, K> {
    repo: R,
    aead: C,
    kdf: K,
}
```

### Unterstützte Operationen

| Methode | Beschreibung |
|----------|---------------|
| `init_vault(password)` | Erstellt neuen Vault mit zufälligem Vault-Key |
| `add_item(password, VaultItem)` | Fügt neuen verschlüsselten Eintrag hinzu |
| `list_items(password)` | Gibt `(UUID, Titel)`-Liste aller Einträge zurück |
| `get_item(password, id)` | Entschlüsselt und gibt einen Eintrag im Klartext zurück |
| `change_master(old_pw, new_pw)` | Ändert das Master-Passwort, rewrappt den Vault-Key |

---

## 🔐 Schlüssel- und Datenfluss

```
1️⃣ Passwort → Argon2id → Master-Key
2️⃣ Master-Key → AEAD Encrypt → Vault-Key (wird verschlüsselt gespeichert)
3️⃣ Vault-Key → AEAD Encrypt → Items (Passwörter, Notizen, etc.)
```

**Alle temporären Schlüssel werden mit `Zeroizing` geschützt und automatisch aus dem Speicher gelöscht.**

---

## 🧪 Beispielverwendung (aus CLI)

```rust
use pwman_core::UseCases;
use pwman_crypto::{XChaChaAead, Argon2Kdf, default_kdf_params};
use pwman_storage::FileVault;

let repo = FileVault { path: "vault.json".into() };
let aead = XChaChaAead;
let kdf = Argon2Kdf;
let kdf_params = default_kdf_params();

let uc = UseCases::new(repo, aead, kdf);
uc.init_vault("meinMasterPasswort", kdf_params)?;
```

---

## 🧰 Abhängigkeiten

| Crate | Zweck |
|-------|--------|
| `anyhow` | Fehlerbehandlung |
| `serde_json` | Serialisierung von Items |
| `uuid` | Eindeutige Identifikation von Items |
| `pwman-domain` | Traits und Datentypen |
| `zeroize` | Sicheres Löschen sensibler Daten |
| `rand` | Kryptographisch sichere Zufallswerte |

---

## 🧪 Tests

Das Crate ist bewusst testbar entworfen:  
Die Implementierungen greifen nur über Interfaces (`VaultRepository`, `Aead`, `Kdf`) auf externe Systeme zu.

Beispiel:
```bash
cargo test -p pwman-core
```

Mit einem In-Memory-Mock für `VaultRepository` lassen sich UseCases ohne IO testen.

---

## 💡 Erweiterungsideen

- 🔄 Rotation von KDF-Parametern (z. B. neue Salt)
- 🧩 Batch-Operationen (Import/Export)
- 🧱 Caching-Schicht für häufig genutzte Vaults/Items

---

## 📜 Lizenz

MIT License — frei verwendbar, modifizierbar und erweiterbar.
