use anyhow::Result;
use base64::Engine;
use clap::{Parser, Subcommand};
use pwman_core::UseCases;
use pwman_crypto::{Argon2Kdf, XChaChaAead, default_kdf_params};
use pwman_storage::FileVault;
use pwman_domain::VaultItem;
use rand::{rngs::OsRng, RngCore};
use rpassword::prompt_password;
use std::io;
use std::io::Write;
use uuid::Uuid;
use zeroize::Zeroize;

#[derive(Parser)]
#[command(name="pwman", version, about="Password Manager")]
struct Cli {
    #[arg(long)]
    vault: Option<String>,

    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    Init,
    Add,
    Delete { id: String },
    Edit  { id: String },
    List,
    Show { id: String },
    ChangeMaster,

    #[cfg(feature = "sync")]
    #[command(name = "sync-log")]
    SyncLog(sync_cmds::SyncLogArgs),
}

#[cfg(feature = "sync")]
mod sync_cmds {
    use clap::{Parser, Subcommand};
    use std::path::PathBuf;
    use uuid::Uuid;

    use pwman_sync_core::{EncryptedBlob, Event, EventLog, Op, VaultState};
    use pwman_sync_filelog::FileEventLog;

    #[derive(Parser, Debug)]
    pub struct SyncLogArgs {
        #[command(subcommand)]
        cmd: SyncLogSubcommand,
    }

    #[derive(Subcommand, Debug)]
    enum SyncLogSubcommand {
        /// Event anhängen (PUT oder DELETE)
        Append {
            /// Basisverzeichnis des FileEventLogs
            #[arg(long)]
            base: PathBuf,
            /// Vault-UUID
            #[arg(long)]
            vault: Uuid,
            /// Version des neuen Events (muss > last_version sein)
            #[arg(long)]
            version: u64,
            /// Für PUT: Item-ID
            #[arg(long)]
            put_item: Option<Uuid>,
            /// Für PUT: Hex-codierter Ciphertext
            #[arg(long)]
            put_hex: Option<String>,
            /// Für DELETE: Item-ID
            #[arg(long)]
            delete_item: Option<Uuid>,
        },
        /// Events seit Version X anzeigen
        ReadSince {
            #[arg(long)]
            base: PathBuf,
            #[arg(long)]
            vault: Uuid,
            #[arg(long, default_value_t = 0)]
            since: u64,
        },
        /// Events reduzieren → aktuellen Zustand zeigen
        Reduce {
            #[arg(long)]
            base: PathBuf,
            #[arg(long)]
            vault: Uuid,
            #[arg(long, default_value_t = 0)]
            since: u64,
            #[arg(long, default_value_t = 10)]
            show: usize,
        },
    }

    pub fn run(args: SyncLogArgs) -> anyhow::Result<()> {
        match args.cmd {
            SyncLogSubcommand::Append { base, vault, version, put_item, put_hex, delete_item } => {
                let mut log = FileEventLog::new(&base);
                let user = Uuid::new_v4(); // später: echte device/user-id

                let ev = match (put_item, put_hex, delete_item) {
                    (Some(item), Some(hex), None) => {
                        let bytes = hex_to_bytes(&hex)
                            .map_err(|e| anyhow::anyhow!("invalid --put_hex: {e}"))?;
                        Event::new(vault, version, user, Op::Put { item_id: item, data: EncryptedBlob(bytes) })
                    }
                    (None, None, Some(item)) => {
                        Event::new(vault, version, user, Op::Delete { item_id: item })
                    }
                    _ => anyhow::bail!("Gib EITHER --put_item + --put_hex ODER --delete_item an."),
                };

                log.append(ev)?;
                println!("OK: appended v{version} → {}", base.display());
            }

            SyncLogSubcommand::ReadSince { base, vault, since } => {
                let log = FileEventLog::new(&base);
                let events = log.read_since(vault, since);
                println!("{}", serde_json::to_string_pretty(&events)?);
            }

            SyncLogSubcommand::Reduce { base, vault, since, show } => {
                let log = FileEventLog::new(&base);
                let evs = log.read_since(vault, since);
                let mut state = VaultState::default();
                state.reduce(evs);

                println!("vault={vault} items={}", state.len());

                if show > 0 {
                    // einfache Übersicht: zuletzt gesehene PUT-Item-IDs ausgeben
                    let evs_all = log.read_since(vault, 0);
                    let mut ids = Vec::new();
                    for ev in evs_all {
                        if let Op::Put { item_id, .. } = ev.op {
                            if !ids.contains(&item_id) { ids.push(item_id); }
                        }
                    }
                    for (i, id) in ids.into_iter().take(show).enumerate() {
                        println!("  [{i}] item_id={id}");
                    }
                }
            }
        }
        Ok(())
    }

    fn hex_to_bytes(s: &str) -> Result<Vec<u8>, String> {
        let s = s.trim();
        if s.len() % 2 != 0 { return Err("hex length must be even".into()); }
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(|e| e.to_string()))
            .collect()
    }
}


fn main() -> Result<()> {
    let cli = Cli::parse();

    let path = cli.vault
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            dirs::config_dir()
                .expect("no config dir")
                .join("pwman")
                .join("vault.json")
        });

    let repo = FileVault { path };
    let aead = XChaChaAead;
    let kdf = Argon2Kdf;
    let uc = UseCases::new(repo, aead, kdf);

    match cli.cmd {
        Cmd::Init => {
            let mut pw1 = prompt_password("Master-Passwort: ")?;
            let mut pw2 = prompt_password("Wiederholen: ")?;
            if pw1 != pw2 {
                pw1.zeroize();
                pw2.zeroize();
                anyhow::bail!("Passwörter stimmen nicht überein");
            }
            let kdf_params = default_kdf_params();
            uc.init_vault(&pw1, kdf_params)?;
            pw1.zeroize();
            pw2.zeroize();
            println!("✓ Vault angelegt");
        }
        Cmd::Add => {
            let mut pw = prompt_password("Master-Passwort: ")?;
            let title = ask("Titel: ")?;
            let username = ask("Benutzername: ")?;
            let pwd_opt = prompt_password("Passwort (leer = generieren): ")?;

            let (password, mut shadow_opt): (String, Option<String>) = if pwd_opt.is_empty() {
                let mut buf = [0u8; 24];
                let mut rng = OsRng;
                rng.fill_bytes(&mut buf);
                let s = base64::engine::general_purpose::STANDARD.encode(buf);
                buf.zeroize();
                (s, None)
            } else {
                (pwd_opt.clone(), Some(pwd_opt))
            };

            let url = opt(ask("URL (optional): ")?);
            let notes = opt(ask("Notizen (optional): ")?);

            let item = VaultItem {
                id: Uuid::nil(),
                title,
                username,
                password,
                url,
                notes,
            };

            uc.add_item(&pw, item)?;
            pw.zeroize();

            if let Some(ref mut s) = shadow_opt {
                s.zeroize();
            }

            println!("✓ Eintrag gespeichert");
        }
        Cmd::Delete { id } => {
            let mut pw = prompt_password("Master-Passwort: ")?;
            let uid = Uuid::parse_str(&id)?;
            uc.delete_item(&pw, uid)?;
            pw.zeroize();
            println!("OK: gelöscht {}", uid);
        }
        Cmd::Edit { id } => {
            let mut pw = prompt_password("Master-Passwort: ")?;
            let uid = Uuid::parse_str(&id)?;
            let mut it = uc.get_item(&pw, uid)?;

            // kleine Helper: Prompt mit Default-Anzeige
            let mut line = String::new();
            let mut ask_def = |label: &str, current: &str| -> anyhow::Result<Option<String>> {
                print!("{label} [{current}] : ");
                io::stdout().flush().ok();
                line.clear();
                io::stdin().read_line(&mut line)?;
                let v = line.trim().to_string();
                if v.is_empty() { Ok(None) } else { Ok(Some(v)) }
            };

            println!("Leer lassen = unverändert. Für optionale Felder: '-' zum Leeren. Für Passwort: '!' generiert ein neues.");

            // Titel
            if let Some(v) = ask_def("Titel", &it.title)? { it.title = v; }

            // Benutzername
            if let Some(v) = ask_def("Benutzername", &it.username)? { it.username = v; }

            // Passwort
            print!("Passwort [•••] : ");
            io::stdout().flush().ok();
            let new_pwd = rpassword::read_password()?;
            if !new_pwd.is_empty() {
                if new_pwd == "!" {
                    use rand::{rngs::OsRng, RngCore};
                    let mut buf = [0u8; 24];
                    let mut rng = OsRng;
                    rng.fill_bytes(&mut buf);
                    let s = base64::engine::general_purpose::STANDARD.encode(buf);
                    it.password = s;
                    buf.zeroize();
                } else {
                    it.password = new_pwd;
                }
            }

            if let Some(v) = ask_def("URL", it.url.as_deref().unwrap_or(""))? {
                if v == "-" { it.url = None; } else { it.url = Some(v); }
            }

            if let Some(v) = ask_def("Notizen", it.notes.as_deref().unwrap_or(""))? {
                if v == "-" { it.notes = None; } else { it.notes = Some(v); }
            }

            uc.edit_item(&pw, it)?;
            pw.zeroize();
            println!("✓ Eintrag aktualisiert");
        }

        Cmd::List => {
            let mut pw = prompt_password("Master-Passwort: ")?;
            let rows = uc.list_items(&pw)?;
            pw.zeroize();
            println!("ID                                   | Titel");
            println!("-------------------------------------|---------------------------");
            for (id, title) in rows {
                println!("{id} | {title}");
            }
        }
        Cmd::Show { id } => {
            let mut pw = prompt_password("Master-Passwort: ")?;
            let uid = Uuid::parse_str(&id)?;
            let it = uc.get_item(&pw, uid)?;
            pw.zeroize();
            println!("Titel    : {}", it.title);
            println!("Benutzer : {}", it.username);
            println!("Passwort : {}", it.password);
            if let Some(u) = it.url { println!("URL      : {u}"); }
            if let Some(n) = it.notes { println!("Notizen  : {n}"); }
        }
        Cmd::ChangeMaster => {
            let mut old = prompt_password("Altes Master-Passwort: ")?;
            let mut n1  = prompt_password("Neues Master-Passwort: ")?;
            let mut n2  = prompt_password("Wiederholen: ")?;
            if n1 != n2 {
                old.zeroize();
                n1.zeroize();
                n2.zeroize();
                anyhow::bail!("Passwörter stimmen nicht überein");
            }

            let kdf_params = default_kdf_params();

            uc.change_master(&old, &n1, kdf_params)?;

            old.zeroize();
            n1.zeroize();
            n2.zeroize();

            println!("✓ Master-Passwort aktualisiert");
        }
        #[cfg(feature = "sync")]
        Cmd::SyncLog(args) => {
            sync_cmds::run(args)?;
        }
    }
    Ok(())
}

fn ask(prompt: &str) -> Result<String> {
    use std::io::{self, Write};
    print!("{prompt}");
    io::stdout().flush().ok();
    let mut s = String::new();
    io::stdin().read_line(&mut s)?;
    Ok(s.trim().to_string())
}

fn opt(s: String) -> Option<String> {
    if s.is_empty() { None } else { Some(s) }
}
