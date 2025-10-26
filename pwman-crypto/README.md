# 🔒 pwman-crypto — Kryptographie-Schicht (AEAD & KDF)

Das `pwman-crypto`-Crate implementiert die gesamte **Kryptographie-Logik** des Passwort-Managers `pwman`.  
Es stellt die konkreten Implementierungen für die in `pwman-domain` definierten Traits `Aead` und `Kdf` bereit.

---

## 🧩 Aufgabenbereich

`pwman-crypto` kapselt sämtliche sicherheitsrelevanten Operationen:

- 🔐 **Verschlüsselung & Entschlüsselung** mit XChaCha20-Poly1305 (AEAD)
- 🧠 **Schlüsselableitung** über Argon2id (passwortbasiert, speicherintensiv)
- 🎲 **Zufallswert-Erzeugung** mit `OsRng`
- 🧾 **Base64-Encoding** für JSON-kompatible Speicherung
- 🧹 **Zeroizing** sensibler Schlüssel nach Verwendung

Ziel ist eine **klare Trennung von Krypto und Logik**, um die Sicherheit und Testbarkeit zu erhöhen.

---

## ⚙️ Hauptkomponenten

### AEAD — Authenticated Encryption with Associated Data

Implementiert den Trait `Aead` aus `pwman-domain`:

```rust
pub struct XChaChaAead;

impl Aead for XChaChaAead {
    fn encrypt(&self, key: &[u8; 32], plaintext: &[u8], ad: &[u8]) -> Result<EncBlob>;
    fn decrypt(&self, key: &[u8; 32], blob: &EncBlob, ad: &[u8]) -> Result<Vec<u8>>;
}
```

**Merkmale:**
- Algorithmus: `XChaCha20-Poly1305`
- Nonce: 24 Byte (zufällig, pro Operation neu generiert)
- AD: Authenticated Data (z. B. `"pwman|v1|vault_key"`)
- Rückgabe: `EncBlob` mit Base64-kodierten Feldern (`nonce_b64`, `ciphertext_b64`)

---

### KDF — Key Derivation Function

Implementiert den Trait `Kdf` aus `pwman-domain`:

```rust
pub struct Argon2Kdf;

impl Kdf for Argon2Kdf {
    fn derive(&self, password: &str, params: &KdfParams) -> Result<Zeroizing<[u8; 32]>>;
}
```

**Merkmale:**
- Algorithmus: `Argon2id (Version 0x13)`
- Parameter:
  - `m_cost_kib`: Arbeitsspeicher in KiB (z. B. 262144 für 256 MiB)
  - `t_cost`: Iterationen
  - `p_cost`: Parallelität
  - `salt_b64`: Salt (Base64-kodiert)
- Rückgabe: `Zeroizing<[u8; 32]>` → Schlüssel wird automatisch aus Speicher gelöscht

Beispiel:

```rust
let params = default_kdf_params();
let key = Argon2Kdf.derive("meinpasswort", &params)?;
```

---

## 🔑 Hilfsfunktionen

| Funktion | Beschreibung |
|-----------|---------------|
| `default_kdf_params()` | Erzeugt neue Argon2-Parameter mit sicherem Salt |
| `generate_key32()` | Generiert zufälligen 32-Byte-Schlüssel (z. B. für Vault-Key) |

---

## 🔐 Sicherheitskonzept

| Komponente | Algorithmus | Zweck |
|-------------|--------------|--------|
| AEAD | XChaCha20-Poly1305 | Authenticated Encryption mit Integrität |
| KDF | Argon2id | Passwort → Master-Key |
| RNG | OsRng | Kryptographisch sicherer Zufall |
| Encoding | Base64 | Serialisierung in JSON |
| Memory | Zeroize | Löscht geheime Daten nach Verwendung |

**Wichtige Schutzmechanismen:**
- Keine Klartext-Schlüssel auf der Festplatte  
- Nonces werden pro Verschlüsselung neu erzeugt  
- Argon2 ist absichtlich speicherintensiv → schützt vor Brute-Force  
- `Zeroize` löscht sensible Daten aus RAM  
- Integration in `change-master`: Vault-Key wird mit neuem Master-Key reverschlüsselt

---

## 🧪 Tests

Empfohlene Testfälle:

| Test | Beschreibung |
|------|---------------|
| ✅ `aead_roundtrip_ok()` | Verschlüsselung → Entschlüsselung ergibt Original |
| 🚫 `aead_wrong_ad_fails()` | Falsches AD führt zu Fehler |
| ⚠️ `aead_tamper_ciphertext_detected()` | Manipulation erkannt |
| 💡 `kdf_is_deterministic_for_same_inputs()` | Gleiche Eingaben → gleicher Key |

Tests ausführen:

```bash
cargo test -p pwman-crypto
```

---

## 🧰 Abhängigkeiten

| Crate | Zweck |
|-------|--------|
| `chacha20poly1305` | AEAD-Verschlüsselung |
| `argon2` | Passwortbasierte Key-Derivation |
| `base64` | Kodierung für Nonce & Ciphertext |
| `anyhow` | Fehlerbehandlung |
| `zeroize` | Sicheres Löschen sensibler Daten |
| `rand_core` | RNG für sichere Zufallszahlen |
| `serde` | Serialisierung (optional) |

---

## 💡 Erweiterungsideen

- 🧱 Integration von `secrecy` (`Secret<[u8; 32]>` statt `[u8; 32]`)  
- 🔁 Unterstützung weiterer AEAD-Algorithmen (z. B. AES-GCM)  
- ⚙️ Anpassbare Argon2-Parameter per Konfiguration  
- 🧮 Benchmark-Tools für KDF-Leistung  
- 🧩 Tests für `change-master`-Rewrap-Vorgang

---

## 📜 Lizenz

MIT License — frei verwendbar, modifizierbar und erweiterbar.