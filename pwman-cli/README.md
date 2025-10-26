# 🧰 pwman-cli — Kommandozeilen-Interface (CLI)

Das `pwman-cli` Crate stellt die **Benutzeroberfläche** des Passwort-Managers `pwman` bereit.  
Es verbindet die Business-Logik (`pwman-core`) mit der Interaktion über die Kommandozeile — sicher, interaktiv und ohne Netzwerk.

---

## 🎯 Ziel

Dieses Crate bietet:
- Eine einfache **Command Line Interface (CLI)** für den Passwort-Tresor  
- Sichere Eingabe von Passwörtern über `rpassword`  
- **Zeroizing** sensibler Daten nach Gebrauch  
- Integration der `pwman-core`-UseCases (`init`, `add`, `list`, `show`, `change-master`)  
- Lokale Datenspeicherung (via `pwman-storage`)  

---

## ⚙️ Hauptkomponenten

### `Cli`-Struktur

Definiert die verfügbaren Befehle und Optionen mithilfe von [`clap`](https://docs.rs/clap):

```rust
#[derive(Parser)]
#[command(name="pwman", version, about="Password Manager")]
struct Cli {
    #[arg(long)]
    vault: Option<String>,

    #[command(subcommand)]
    cmd: Cmd,
}
```

---

### `Cmd`-Enum

Liste aller unterstützten Subcommands:

```rust
#[derive(Subcommand)]
enum Cmd {
    Init,
    Add,
    List,
    Show { id: String },
    ChangeMaster,
}
```

| Befehl | Beschreibung |
|--------|---------------|
| `init` | Neuen Tresor erstellen |
| `add` | Neuen Eintrag hinzufügen |
| `list` | Alle gespeicherten Einträge auflisten |
| `show <uuid>` | Einzelnen Eintrag im Klartext anzeigen |
| `change-master` | Ändert das Master-Passwort und re-encryptet den Vault-Key |

---

### `main()`

Der Einstiegspunkt verbindet alles:

1. Parst CLI-Argumente über `clap`
2. Initialisiert die Abhängigkeiten:
   - `FileVault` (Speicherbackend)
   - `XChaChaAead` (AEAD-Verschlüsselung)
   - `Argon2Kdf` (Schlüsselableitung)
3. Führt den passenden `UseCase` aus (`pwman-core`)
4. Löscht sensible Daten aus dem Speicher (Zeroize)

---

## 🧠 Beispielablauf

```bash
# Tresor anlegen
pwman init

# Eintrag hinzufügen
pwman add

# Einträge anzeigen
pwman list

# Eintrag im Klartext anzeigen
pwman show <uuid>

# Master-Passwort ändern
pwman change-master
```

---

## 🗝️ Passwort-Handling und Sicherheit

Die CLI nutzt das Crate [`zeroize`](https://docs.rs/zeroize), um Passwörter und Schlüsselmaterial nach der Verwendung sicher aus dem Arbeitsspeicher zu entfernen.

### Beispiel:
```rust
let mut pw = prompt_password("Master-Passwort: ")?;
// ...
pw.zeroize();
```

### Highlights:
- `rpassword` verhindert Echo im Terminal  
- Zeroize nach jeder Verwendung: alle eingegebenen Passwörter und generierten Bytes werden nach Verwendung gelöscht  
- Zufällige Passwörter werden aus 24 Bytes (Base64-codiert) erzeugt  
---

## 💾 Standard-Speicherort

Wenn kein Pfad angegeben ist, legt die CLI die Datei hier an:

```
~/.config/pwman/vault.json
```

Alternativ:

```bash
pwman --vault ./mein_tresor.json init
```

---

## 🧩 Zusammenspiel mit anderen Crates

| Crate | Rolle |
|-------|--------|
| `pwman-core` | Business-Logik, UseCases |
| `pwman-domain` | gemeinsame Datentypen & Traits |
| `pwman-crypto` | KDF (Argon2id) + AEAD (XChaCha20-Poly1305) |
| `pwman-storage` | Speicherung als JSON im Dateisystem |
| `pwman-cli` | Benutzeroberfläche & Interaktion |

---

## 📚 Weitere Abhängigkeiten

| Crate | Zweck |
|-------|--------|
| `clap` | CLI-Parsing & Subcommands |
| `rpassword` | Sichere Passwort-Eingabe |
| `dirs` | Nutzerpfade (z. B. `~/.config`) |
| `anyhow` | Fehlerbehandlung |
| `base64` | Encoding für generierte Passwörter |
| `uuid` | Eindeutige IDs für Einträge |
| `zeroize` | Speicherhärtung (RAM-Löschung) |

---

## 💡 Erweiterungsideen

- 🔄 Command `export` / `import`
- 🧰 Passwort-Clipboard (z. B. `copypasta`)
- 🧱 CLI-Kommandos zu Modulen refaktorisieren
- 🧪 Integrationstests (CLI → Core → Storage)
- 💻 Optionales TUI-Frontend mit `ratatui`

---

## 📜 Lizenz

MIT License — frei verwendbar, modifizierbar und erweiterbar.
