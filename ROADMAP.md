# 🗺️ pwman ROADMAP — Von MVP zu Produktiv-Release

Diese Roadmap beschreibt die nächsten Schritte, um den Passwort-Manager `pwman`
von einem **funktionierenden MVP** zu einem **produktiv nutzbaren Tool** weiterzuentwickeln.

---

## 🏁 Aktueller Stand (MVP)

- ✅ CLI mit `init`, `add`, `list`, `show`
- ✅ Sichere Kryptographie (XChaCha20-Poly1305 + Argon2id)
- ✅ Lokale JSON-basierte Speicherung
- ✅ Saubere Clean-Architecture (domain / core / crypto / storage / cli)
- ✅ Zero-Knowledge-Konzept (keine Server, keine Cloud)
- ✅ Zeroizing für Passwörter & Schlüssel (Core + CLI + Crypto)
- ✅ Modulare Crate-Struktur mit separater README pro Modul

---

## 🚀 Nächste Meilensteine

### 🔒 1. Sicherheit & Schlüsselmanagement

| Aufgabe | Beschreibung | Status |
|----------|--------------|--------|
| ✅ Zeroizing für Keys | `Zeroizing<[u8; 32]>` für Master- & Vault-Key implementiert | ✅ Erledigt |
| ✅ Master-Password ändern | CLI-Command `change-master` implementiert | ✅ Erledigt |
| 🟡 Vault-Integrität prüfen | Optionale HMAC oder AEAD-Verification über gesamten Vault | 🟡 Geplant |
| 🟡 Zufällige Passwort-Policy | Verbesserter Generator mit Zeichenklassen & Länge | 🟡 Geplant |

---

### 💾 2. Speicher- & Dateihandling

| Aufgabe | Beschreibung | Priorität |
|----------|--------------|-----------|
| ✅ Versionierung (`meta.version`) | Vault-Struktur versioniert, für spätere Migration | ✅ Erledigt |
| ✅ Atomare Speicherung | `.tmp`-basierter Schreibvorgang implementiert | ✅ Erledigt |
| 🟡 Automatische Backups | `.bak` oder Zeitstempel-Dateien beim Speichern | 🟡 Mittel |
| 🟡 Fehlerbehandlung beim Laden | Freundliche Fehlermeldung bei JSON- oder Formatfehlern | 🟡 Mittel |

---

### 🧱 3. Core & Use-Cases

| Aufgabe | Beschreibung | Priorität |
|----------|--------------|-----------|
| ✅ `change-master` | Master-Passwort ändert KDF + wrapped Vault-Key | ✅ Erledigt |
| 🟡 `export` / `import` | Exportiere/Importiere Vault-Einträge als JSON/CSV (mit Warnung) | 🟡 Mittel |
| 🟡 Mehrere Vaults | CLI-Option für alternative Vault-Pfade | 🟡 Mittel |
| 🔥 Tests für Core-Logik | Unit-Tests für `add_item`, `list_items`, `get_item` | 🔥 Hoch |

---

### 🧪 4. Tests & Qualität

| Typ | Ziel | Tools |
|-----|------|-------|
| Unit-Tests | AEAD, KDF, Vault-Repository | `cargo test` |
| Integrationstests | CLI → Core → Storage End-to-End | `assert_cmd`, `tempfile` |
| Property-Tests | "Encrypt + Decrypt = Plaintext" | `proptest` |
| Benchmarking | Argon2 / AEAD Performance | `criterion` |

---

### 💡 5. UX & CLI-Verbesserungen

| Feature | Beschreibung |
|----------|--------------|
| `--verbose` / `--quiet` | Logging-Level steuern |
| `--export` | JSON/CSV-Export der Einträge |
| Passwort-Clipboard | Integration mit `copypasta` oder `arboard` |
| Farben & Icons | ANSI-Farben für CLI-Ausgabe (optional) |
| `help` & `version` | Erweiterte `clap`-Doku |

---

### ⚙️ 6. Konfiguration & Plattform

| Aufgabe | Beschreibung | Priorität |
|----------|--------------|-----------|
| Config-Datei | `~/.config/pwman/config.toml` für Standardpfade & KDF-Settings | 🟡 Mittel |
| Cross-Compile | Release-Builds für macOS, Windows, Linux | 🟢 Niedrig |
| GitHub Actions | CI für Tests & Builds | 🟢 Niedrig |

---

### 📜 7. Dokumentation & Sicherheit

| Datei | Zweck |
|--------|--------|
| `docs/architecture.md` | Aufbau, Module, Datenfluss |
| `SECURITY.md` | Bedrohungsmodell, bekannte Risiken |
| `CONTRIBUTING.md` | Guidelines für Beiträge |
| `CHANGELOG.md` | Versionsverlauf |

---

### ☁️ 8. pwman-sync & Cloud-Service

Ziel: Ende-zu-Ende-verschlüsselter Synchronisations- und Sharing-Service, der sowohl **Self-Hosting** als auch einen späteren **Managed-Cloud-Betrieb** ermöglicht (ähnlich 1Password / Bitwarden).

| Aufgabe | Beschreibung | Priorität |
|----------|--------------|-----------|
| 🔐 Schlüsselhierarchie | MasterPassword → Argon2id → RootKey → VaultKeys → ItemKeys | 🔥 Hoch |
| 🌍 Sync-Protokoll (Delta / Events) | Append-only Event-Log pro Vault mit `since`-Pull / Push | 🔥 Hoch |
| 🧩 Server-API (MVP) | Rust Axum-Service: `/v1/vaults/{id}/events`, `/v1/auth` (OPAQUE/SRP) | 🔥 Hoch |
| 📡 CLI-Integration | `pwman login`, `pwman sync pull|push`, `pwman vault share` | 🔥 Hoch |
| 🧠 Sharing / Organisationen | VaultKey-Envelope (ECDH X25519 + AEAD), Rollen & Einladungen | 🟡 Mittel |
| 🔒 Sicherheits-Audit | Bedrohungsmodell + Code-Review der Crypto-Primitives | 🟡 Mittel |
| 🧰 Self-Hosting | Docker-Compose / Helm Chart (Postgres + API + S3) | 🟢 Niedrig |
| 💸 Cloud-Service-Planung | Preisstufen (Free / Pro / Teams), Account-Lifecycle | 🟢 Niedrig |

#### 🔄 Meilensteine (pwman-sync)
1. Auth (OPAQUE/SRP) + User/Vault/Device Modelle  
2. Event-Store & Delta Sync mit LWW-Merge  
3. CLI-Commands für Login/Sync/Share  
4. Basis-WebSocket Push (optional)  
5. Hardening + Dokumentation + Release  

---

## 🧭 Empfohlene Reihenfolge

1️⃣ Core-Tests & CLI-Integrationstests  
2️⃣ Export / Import & Clipboard-Support  
3️⃣ **pwman-sync MVP (Authentifizierung + Delta Sync)**  
4️⃣ Dokumentation & CI-Setup  

---

## 📦 Langfristige Ideen

- 🔐 Hardware-Token-Unterstützung (z. B. YubiKey, Passkeys)
- 🌐 Web-/Desktop-Frontend (Tauri oder egui)
- 🧠 Automatische Re-Encryption bei Parameteränderung
- ☁️ **Managed pwman Cloud Service** mit Zero-Knowledge-Backend
- 🧩 Plugin-System für alternative Speicher-Backends (SQLite, WebDAV, Cloud)

---

## 📜 Lizenz

MIT License — frei verwendbar, modifizierbar und erweiterbar.
