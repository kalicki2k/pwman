# 📦 CHANGELOG

## [1.0.0] — 2025-10-20  
### 🚀 **Erster offizieller Release**

Der erste stabile Release von **pwman**, einem sicheren, lokal ausgeführten Zero-Knowledge Passwort-Manager in Rust.  
Alle Funktionen für eine produktive, vollständig offline nutzbare Passwortverwaltung sind enthalten.

---

### ✨ **Neue Funktionen**

#### 🔐 Sicherheit
- **XChaCha20-Poly1305 AEAD** für starke, authentifizierte Verschlüsselung  
- **Argon2id (V0x13)** als speicherintensive Key-Derivation-Function  
- **Zeroizing** aller sensiblen Daten (Passwörter, Master- & Vault-Keys)  
- **Atomare Speicherung** mit temporären Dateien (`.tmp`)  
- **Vault-Versionierung (`meta.version`)** für zukünftige Migrationen  
- **Master-Passwort-Änderung** (`change-master`) mit sicherer Re-Encryption des Vault-Keys  

---

#### 💾 Speicherung & Datenformat
- Lokale, verschlüsselte JSON-Datei (`~/.config/pwman/vault.json`)  
- Struktur:
  ```json
  {
    "meta": {
      "version": 1,
      "kdf": {...},
      "wrapped_vault_key": {...}
    },
    "items": [...]
  }
  ```
- Verwendung von **Base64-Encoding** für Nonces und Ciphertexts  
- Automatische Erstellung des Konfigurationsverzeichnisses  

---

#### 💬 CLI-Funktionen

| Befehl | Beschreibung |
|--------|---------------|
| `init` | Erstellt neuen verschlüsselten Vault |
| `add` | Fügt neuen Eintrag hinzu (mit optional generiertem Passwort) |
| `list` | Zeigt IDs und Titel aller gespeicherten Einträge |
| `show <id>` | Zeigt einen Eintrag im Klartext |
| `change-master` | Ändert das Master-Passwort und re-encryptet den Vault-Key |

- Sichere Passworteingabe mit `rpassword` (keine Anzeige im Terminal)  
- Automatisches Löschen sensibler Eingaben nach Verwendung  

---

#### ⚙️ Technische Basis

| Komponente | Technologie |
|-------------|--------------|
| AEAD | XChaCha20-Poly1305 |
| KDF | Argon2id |
| RNG | OsRng |
| Encoding | Base64 |
| Speicherhärtung | Zeroize |
| Fehlerbehandlung | anyhow |

---

### 🧱 Verbesserungen
- Einheitliche, robuste Fehlerbehandlung  
- Sichere Schlüsselverwaltung mit `Zeroizing<[u8; 32]>`  
- JSON-Serialisierung über `serde_json`  
- Automatische Vault-Pfaderstellung  
- Konsistente, modulare Code-Basis  

---

### 🧭 Nächste Schritte
- 🧪 Tests (Unit- & Integrationstests)  
- 💾 Backup-Mechanismus für Vaults  
- 📤 Export / Import (JSON / CSV)  
- 📋 Optional: Passwort-Clipboard-Support  
- ⚙️ CI/CD-Setup für Builds und Tests  

---

### 📜 Lizenz
**MIT License** — frei verwendbar, modifizierbar und erweiterbar.  
© 2025 pwman  
