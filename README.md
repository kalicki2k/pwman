# 🛡️ pwman — Zero‑Knowledge Passwort‑Manager

`pwman` ist ein schlanker, lokal ausgeführter Passwort‑Tresor für die Kommandozeile – ohne Cloud, ohne Tracking, mit sicherer Ende‑zu‑Ende‑Verschlüsselung (AEAD + Argon2id).  

---

## ✨ Features

- 🔐 **Zero‑Knowledge‑Design** — nur du kennst dein Master‑Passwort
- 🧠 **Argon2id** als KDF (speicherintensiv, konfigurierbar)
- 🔒 **XChaCha20‑Poly1305** (AEAD) für Vertraulichkeit & Integrität
- 🧹 **Zeroize** von Master‑Key, Vault‑Key und CLI‑Passwörtern
- 🗂️ **JSON‑Vault** lokal im Nutzerverzeichnis (`~/.config/pwman/vault.json`)
- 💬 **CLI‑Kommandos:** `init`, `add`, `list`, `show`, `change-master`
- 🧰 Keine Netzwerkanbindung, keine externen Server

---

## 🧩 Projekt-Struktur

```
pwman/
├─ pwman-domain   # Traits & Modelle (Aead, Kdf, VaultRepository, EncBlob, KdfParams, VaultItem)
├─ pwman-crypto   # Implementiert Aead (XChaCha20-Poly1305) & Kdf (Argon2id)
├─ pwman-storage  # JSON-basierter Storage (FileVault)
├─ pwman-core     # UseCases: init_vault, add_item, list_items, get_item, change_master
└─ pwman-cli      # Kommandozeilen-Interface
```

Jedes Modul ist ein eigenständiges Crate mit klarer Verantwortung.  
Das CLI (`pwman-cli`) bindet die anderen als Librarys ein.

---

## ⚙️ Installation

### Voraussetzungen
- 🦀 Rust Toolchain
  ```bash
  curl https://sh.rustup.rs -sSf | sh
  ```

### Build
```bash
git clone https://github.com/kalicki2k/pwman.git
cd pwman
cargo build --release
```

Binary:
```
target/release/pwman
```

Optional ins `PATH`:
```bash
sudo cp target/release/pwman /usr/local/bin/
```

---

### 🚀 Nutzung

### Tresor anlegen
```bash
pwman init
```
Erstellt eine neue, verschlüsselte Vault-Datei (Standardpfad: `~/.config/pwman/vault.json`).

---

### Eintrag hinzufügen
```bash
pwman add
```
Fragt interaktiv Titel, Benutzername, Passwort (oder generiert automatisch eins), URL und Notizen ab.

---

### Einträge auflisten
```bash
pwman list
```
Zeigt eine tabellarische Übersicht aller gespeicherten Einträge mit deren UUID und Titel.

---

### Eintrag im Klartext anzeigen
```bash
pwman show <uuid>
```
Entschlüsselt und zeigt alle Felder (Titel, Benutzername, Passwort, URL, Notizen) im Klartext an.

---

### Eintrag bearbeiten
```bash
pwman edit <uuid>
```
Lädt den bestehenden Eintrag und fragt neue Werte ab:
- **Leer lassen** → alter Wert bleibt.
- **“-”** → optionales Feld (URL/Notizen) löschen.
- **“!”** → neues Passwort generieren.

---

### Eintrag löschen
```bash
pwman delete <uuid>
```
Entfernt den angegebenen Eintrag dauerhaft aus dem Tresor.

---

### Master-Passwort ändern
```bash
pwman change-master
```
Leitet aus dem neuen Passwort einen **neuen Master-Key (Argon2id)** ab und **wickelt den bestehenden Vault-Key neu ein** („re-wrap“).  
Die Einträge bleiben dabei unverändert – sie bleiben mit dem gleichen Vault-Key verschlüsselt.


---

## 🔐 Sicherheitsarchitektur

### Schlüsselhierarchie
```
Master-Passwort --(Argon2id)--> Master-Key
Master-Key --(AEAD)--> Vault-Key (verschlüsselt gespeichert)
Vault-Key --(AEAD)--> Items (verschlüsselt gespeichert)
```

### Speicherhärtung
- `Zeroize` löscht sensible Daten im RAM (Master‑Key, Vault‑Key, CLI‑Passwörter).
- Keine Klartext‑Passwörter auf der Platte.
- JSON enthält Base64‑kodierte Nonces & Ciphertexts.

---

## 🧩 Wichtige Crates

| Crate | Zweck |
|------|------|
| `argon2` | Passwortbasierte Schlüsselableitung (Argon2id) |
| `chacha20poly1305` | AEAD‑Verschlüsselung (XChaCha20‑Poly1305) |
| `serde`, `serde_json` | Serialisierung |
| `clap` | CLI‑Parsing |
| `rand_core` | sichere Zufallszahlen |
| `base64` | Encoding |
| `dirs` | Nutzerpfade |
| `rpassword` | verdeckte Passworteingabe |
| `zeroize` | RAM‑Löschung sensibler Daten |
| `anyhow` | Fehlerbehandlung |

---

## 🧪 Tests

- Krypto‑Roundtrips (AEAD), KDF‑Determinismus
- Core‑UseCases (Add/List/Show/Change‑Master) — via Mocks testbar
```bash
cargo test --workspace
```

---

## 🛣️ Roadmap (Kurz)

- **DONE:** Zeroizing für Keys & Passwörter
- **NEXT:** Vault‑Versionierung & atomare Speicherung
- **NEXT:** Unit/Integrationstests ausbauen
- **NEXT:** Export/Import, Clipboard‑Support

Vollständige Roadmap: `ROADMAP.md`

---

## ⚠️ Hinweise

- **Backups:** Ohne Master‑Passwort ist der Zugriff unmöglich.
- **Master‑Passwort stark wählen:** Sicherheit hängt davon ab.
- **Kein Cloud‑Sync:** Alles lokal. (Spätere Backends optional.)

---

## 📜 Lizenz

MIT License — frei verwendbar, modifizierbar und erweiterbar.