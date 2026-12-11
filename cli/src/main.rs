mod ask;
mod mark;
mod style;

use std::io::{Read, Write};
use std::path::PathBuf;

use anyhow::{Context, Result, anyhow, bail};
use clap::{Args, CommandFactory, Parser, Subcommand};
use presto_core::generator::{PassphraseRules, PasswordRules};
use presto_core::{
    Access, Item, ItemType, RecoveryKey, SecretKey, Vault, check, generator, io, totp,
};
use serde_json::{Value, json};
use zeroize::Zeroizing;

use presto_local::{activity, home, home::Home, now_ms};

#[derive(Parser)]
#[command(
    name = "presto",
    version,
    about = "Presto password manager. Agents get names and sites, never secret values."
)]
struct Cli {
    #[arg(
        long,
        global = true,
        help = "Vault file to use (default: this device's vault)"
    )]
    vault: Option<PathBuf>,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    #[command(about = "Make a new vault on this device")]
    Init {
        #[arg(long, help = "Where to save the recovery kit (default: Downloads)")]
        kit: Option<PathBuf>,
    },
    #[command(
        about = "Sync through a cloud folder (iCloud Drive, Dropbox, Google Drive, OneDrive...)"
    )]
    Sync {
        #[command(subcommand)]
        action: Option<SyncCmd>,
        #[arg(long)]
        json: bool,
    },
    #[command(about = "Use a vault made on another device (e.g. in a synced folder)")]
    Join {
        #[arg(help = "A vault file, or a sync folder that has one")]
        path: PathBuf,
        #[arg(
            long,
            help = "Open it with the recovery key instead of password + secret key"
        )]
        recovery: bool,
    },
    #[command(about = "Unlock the vault on this device")]
    Unlock {
        #[arg(
            long = "for",
            help = "15m, 1h, 4h, 8h, 1d, 1w or never (default: the auto-lock setting)"
        )]
        duration: Option<String>,
    },
    #[command(about = "Lock the vault now")]
    Lock,
    #[command(about = "Vault, lock and device state")]
    Status {
        #[arg(long)]
        json: bool,
    },
    #[command(about = "Set how long an unlock lasts")]
    AutoLock { duration: String },
    #[command(
        about = "Let agents use items marked 'always' while the vault is locked, on this device (on|off, a person only)"
    )]
    AlwaysWhileLocked { state: String },
    #[command(about = "List items: names, sites and field labels, never values")]
    List {
        query: Option<String>,
        #[arg(long = "type")]
        kind: Option<String>,
        #[arg(long)]
        json: bool,
    },
    #[command(about = "Show one item; secret values stay hidden")]
    Show {
        item: String,
        #[arg(long)]
        json: bool,
    },
    #[command(about = "Print secret values (a person only, asks for the vault password)")]
    Reveal { item: String, field: Option<String> },
    #[command(about = "Copy a value to the clipboard for 30 seconds (a person only)")]
    Copy { item: String, field: Option<String> },
    #[command(about = "Current one-time code (a person only)")]
    Totp { item: String },
    #[command(about = "Add an item")]
    Add {
        #[arg(
            help = "login, card, identity, note, bank_account, national_id, passport, driver_license, health_insurance, wifi, api_credential, ssh_key, software_license"
        )]
        kind: String,
        title: String,
        #[command(flatten)]
        edit: EditArgs,
    },
    #[command(about = "Change an item")]
    Edit {
        item: String,
        #[arg(long)]
        title: Option<String>,
        #[arg(long = "remove", help = "Remove a field")]
        remove: Vec<String>,
        #[command(flatten)]
        edit: EditArgs,
    },
    #[command(about = "Delete items (asks for approval)")]
    Rm {
        items: Vec<String>,
        #[arg(long)]
        why: Option<String>,
    },
    #[command(about = "Generate a password or passphrase and print it")]
    Generate(GenArgs),
    #[command(about = "Import a CSV or Presto JSON export (asks for approval)")]
    Import {
        file: PathBuf,
        #[arg(long, help = "Only show what would be imported")]
        dry_run: bool,
        #[arg(long)]
        json: bool,
    },
    #[command(about = "Export to a file (a person only)")]
    Export {
        file: PathBuf,
        #[arg(long, default_value = "csv", help = "csv or json")]
        format: String,
        #[arg(long)]
        no_passwords: bool,
        #[arg(long)]
        no_notes: bool,
        #[arg(long)]
        no_totp: bool,
    },
    #[command(about = "Find weak, reused, old, duplicate and expiring items")]
    Check {
        #[arg(long)]
        json: bool,
        #[arg(
            long,
            help = "Also look passwords up in known leaks (sends only the first 5 characters of each password's SHA-1 to api.pwnedpasswords.com)"
        )]
        breach: bool,
    },
    #[command(about = "Merge another copy of this vault into it (e.g. a sync conflict copy)")]
    Merge {
        file: PathBuf,
        #[arg(long)]
        json: bool,
    },
    #[command(about = "Run a command with secrets in its environment (asks for approval)")]
    Run {
        #[arg(long = "env", value_name = "NAME=ITEM[/FIELD]", required = true)]
        env: Vec<String>,
        #[arg(long)]
        why: Option<String>,
        #[arg(last = true, required = true)]
        command: Vec<String>,
    },
    #[command(about = "Change the vault password")]
    Passwd,
    #[command(about = "Make a new recovery key; the old one stops working")]
    RecoveryKey,
    #[command(about = "Forgot the password: open with the recovery key and set a new one")]
    Recover {
        #[arg(
            long,
            help = "Use emergency pieces from trusted people instead of the recovery key"
        )]
        pieces: bool,
    },
    #[command(about = "Split the recovery key into pieces for trusted people (a person only)")]
    EmergencyKit {
        #[arg(long, default_value_t = 3, help = "How many people get a piece")]
        people: u8,
        #[arg(long, default_value_t = 2, help = "How many pieces open the vault")]
        need: u8,
        #[arg(long, help = "Folder for the piece files (default: Downloads)")]
        out: Option<PathBuf>,
    },
    #[command(about = "What was used, when, by whom and why (this device)")]
    Activity {
        item: Option<String>,
        #[arg(long)]
        json: bool,
    },
    #[command(
        about = "Sign in for an agent: the app asks you, then fills the open browser tab. Values never reach the agent."
    )]
    Fill {
        item: String,
        #[arg(
            long,
            help = "A few words on what this is for; kept in the item's activity"
        )]
        why: Option<String>,
    },
    #[command(
        about = "Connect the Presto browser extension to this app (Chrome, Brave, Edge, Arc, Vivaldi, Firefox)"
    )]
    InstallBrowser {
        #[arg(long, help = "Path to presto-bridge (default: next to this program)")]
        bridge: Option<PathBuf>,
    },
    #[command(
        about = "Print this vault's sharing key; give it to people who want to share items with you"
    )]
    ShareKey,
    #[command(
        about = "Seal one item for another person's vault (a person only); they open it with presto receive"
    )]
    Share {
        item: String,
        #[arg(long, help = "Their sharing key (PP1-...) or a file holding it")]
        to: String,
        #[arg(long, help = "Your name as they will see it")]
        from: String,
        #[arg(long, help = "Where to write the share file")]
        out: PathBuf,
    },
    #[command(about = "Add an item someone shared with you")]
    Receive {
        file: PathBuf,
        #[arg(long)]
        json: bool,
    },
    #[command(
        about = "See or change the app's settings (no key: list them; key: show one; key value: set it)"
    )]
    Config {
        key: Option<String>,
        value: Option<String>,
        #[arg(long)]
        json: bool,
    },
    #[command(about = "Tell the running app to do something; see presto actions")]
    Do {
        action: String,
        args: Vec<String>,
        #[arg(long)]
        json: bool,
    },
    #[command(about = "List what presto do can tell the app to do")]
    Actions {
        #[arg(long)]
        json: bool,
    },
    #[command(hide = true, name = "__clear-clipboard")]
    ClearClipboard { seconds: u64 },
}

#[derive(Subcommand)]
enum SyncCmd {
    #[command(about = "Sync this vault through a folder")]
    Set { folder: PathBuf },
    #[command(about = "Stop syncing (the files already there stay)")]
    Off,
}

#[derive(Args, Default)]
struct EditArgs {
    #[arg(long = "url", help = "Website (repeat for more)")]
    urls: Vec<String>,
    #[arg(
        long = "set",
        value_name = "LABEL=VALUE",
        help = "Set a field; do not put secrets on the command line"
    )]
    set: Vec<String>,
    #[arg(long = "secret", value_name = "LABEL", help = "Mark a field as secret")]
    secret: Vec<String>,
    #[arg(
        long = "ask",
        value_name = "LABEL",
        help = "Type a field's value at the terminal, hidden"
    )]
    ask: Vec<String>,
    #[arg(
        long = "stdin",
        value_name = "LABEL",
        help = "Read one field's value from standard input"
    )]
    stdin: Option<String>,
    #[arg(long, value_name = "LABEL", num_args = 0..=1, default_missing_value = "", help = "Generate a new password into the item without showing it")]
    generate: Option<String>,
    #[arg(long, help = "With --generate: a passphrase of this many words")]
    words: Option<usize>,
    #[arg(long, help = "Type the 2FA key or otpauth link at the terminal")]
    totp_ask: bool,
    #[arg(long)]
    notes: Option<String>,
    #[arg(long = "tag")]
    tags: Vec<String>,
    #[arg(long)]
    folder: Option<String>,
    #[arg(long)]
    favorite: Option<bool>,
    #[arg(long, help = "Agent access: always, unlocked or never")]
    access: Option<String>,
    #[arg(long)]
    why: Option<String>,
}

#[derive(Args)]
struct GenArgs {
    #[arg(long, default_value_t = 20)]
    length: usize,
    #[arg(long, help = "A passphrase of this many words instead")]
    words: Option<usize>,
    #[arg(long)]
    no_upper: bool,
    #[arg(long)]
    no_lower: bool,
    #[arg(long)]
    no_digits: bool,
    #[arg(long)]
    no_symbols: bool,
    #[arg(long, default_value = "-")]
    separator: String,
    #[arg(long, help = "Add a number to a passphrase")]
    number: bool,
}

fn main() {
    if std::env::args_os().len() == 1 {
        style::banner(&[
            format!(
                "{} {}",
                style::bold("Presto"),
                style::dim(env!("CARGO_PKG_VERSION"))
            ),
            "Free, open source password manager.".into(),
            style::dim("Agents get names and sites, never secret values."),
        ]);
        let _ = Cli::command()
            .about(clap::builder::Resettable::<clap::builder::StyledStr>::Reset)
            .print_help();
        return;
    }
    let cli = Cli::parse();
    if let Err(e) = run(cli) {
        eprintln!("{} {e:#}", style::error_prefix());
        std::process::exit(1);
    }
}

fn app_call(home: &Home, action: &str, args: Value) -> Result<Value> {
    let agent = ask::agent();
    let mut client = presto_bridge::client::Client::connect(&home.dir, agent.as_deref())
        .map_err(|e| anyhow!("the Presto app is not running; open it first ({e:#})"))?;
    client.call(json!({ "op": "app", "action": action, "args": args }))
}

fn print_setting(s: &Value) {
    let value = match &s["value"] {
        Value::String(v) => v.clone(),
        other => other.to_string(),
    };
    println!(
        "{:<22} {:<14} {}",
        style::bold(s["key"].as_str().unwrap_or("")),
        value,
        style::dim(format!(
            "{} ({})",
            s["about"].as_str().unwrap_or(""),
            s["choices"].as_str().unwrap_or("")
        ))
    );
}

fn parse_minutes(text: &str) -> Result<u64> {
    Ok(match text.trim().to_lowercase().as_str() {
        "15m" => 15,
        "1h" => 60,
        "4h" => 240,
        "8h" => 480,
        "1d" => 1440,
        "1w" => 10080,
        "never" | "0" => 0,
        other => bail!("{other} is not one of 15m, 1h, 4h, 8h, 1d, 1w, never"),
    })
}

fn when(ms: u64) -> String {
    if ms == 0 {
        return "never".into();
    }
    let left = ms.saturating_sub(now_ms()) / 60_000;
    match left {
        0 => "in under a minute".into(),
        m if m < 120 => format!("in {m} minutes"),
        m if m < 2880 => format!("in {} hours", m / 60),
        m => format!("in {} days", m / 1440),
    }
}

fn run(cli: Cli) -> Result<()> {
    if let Cmd::ClearClipboard { seconds } = cli.cmd {
        return clear_clipboard(seconds);
    }
    if let Cmd::Generate(g) = &cli.cmd {
        let value = generate(g)?;
        println!("{}", value.as_str());
        return Ok(());
    }
    let mut home = Home::open(cli.vault.clone())?;
    match cli.cmd {
        Cmd::Init { kit } => init(&mut home, kit),
        Cmd::Join { path, recovery } => join(&mut home, path, recovery),
        Cmd::Sync { action, json } => sync_cmd(&mut home, action, json),
        Cmd::Unlock { duration } => {
            let doc = home.read_doc()?;
            let sk = home.secret_key(doc.vault_id())?.ok_or_else(|| {
                anyhow!("this device has no secret key for this vault; run `presto join`")
            })?;
            let pw = ask::password(&home, "Vault password: ")?;
            let vault = Vault::unlock(doc, &pw, &sk, &home.device.device_id)?;
            let minutes = duration.as_deref().map(parse_minutes).transpose()?;
            let until = home.keep_session(&vault, minutes)?;
            println!(
                "{}",
                style::done(format!("Unlocked. Locks {}.", when(until)))
            );
            Ok(())
        }
        Cmd::Lock => {
            let doc = home.read_doc()?;
            home.end_session(doc.vault_id())?;
            println!("{}", style::done("Locked."));
            Ok(())
        }
        Cmd::Status { json } => status(&home, json),
        Cmd::AlwaysWhileLocked { state } => {
            let on = match state.as_str() {
                "on" => true,
                "off" => false,
                _ => bail!("say on or off"),
            };
            if on {
                let vault = home.unlocked()?;
                ask::person(
                    &home,
                    vault.doc(),
                    "Letting agents use 'always' items while locked",
                )?;
                home.device.always_while_locked = true;
                home.save_device()?;
                let n = home.keep_always(&vault)?;
                println!(
                    "On. {n} item(s) marked 'always' stay usable by agents while the vault is locked, with your approval each time."
                );
            } else {
                home.device.always_while_locked = false;
                home.save_device()?;
                if let Ok(doc) = home.read_doc() {
                    home.forget_always(doc.vault_id())?;
                }
                println!("Off. Agents need the vault unlocked for every item.");
            }
            Ok(())
        }
        Cmd::AutoLock { duration } => {
            home.device.auto_lock_minutes = parse_minutes(&duration)?;
            home.save_device()?;
            println!(
                "{}",
                style::done(format!(
                    "Auto-lock set to {duration}. It applies from the next unlock."
                ))
            );
            Ok(())
        }
        Cmd::List { query, kind, json } => list(&home, query, kind, json),
        Cmd::Show { item, json } => show(&home, &item, json),
        Cmd::Reveal { item, field } => reveal(&home, &item, field),
        Cmd::Copy { item, field } => copy(&home, &item, field),
        Cmd::Totp { item } => {
            let vault = home.unlocked()?;
            let id = vault.find(&item)?;
            let it = vault.get(&id)?;
            let seed = it
                .totp
                .as_deref()
                .ok_or_else(|| anyhow!("{} has no 2FA key", it.title))?;
            ask::person(&home, vault.doc(), "Showing a one-time code")?;
            let t = totp::Totp::parse(seed)?;
            let secs = now_ms() / 1000;
            println!("{}  ({}s left)", t.code_at(secs), t.seconds_left(secs));
            activity::note(&home, &ask::who(), &id, &it.title, "totp", None)
        }
        Cmd::Add { kind, title, edit } => add(&home, &kind, &title, edit),
        Cmd::Edit {
            item,
            title,
            remove,
            edit,
        } => edit_item(&home, &item, title, remove, edit),
        Cmd::Rm { items, why } => remove(&home, &items, why),
        Cmd::Import {
            file,
            dry_run,
            json,
        } => import(&home, &file, dry_run, json),
        Cmd::Export {
            file,
            format,
            no_passwords,
            no_notes,
            no_totp,
        } => export(&home, &file, &format, no_passwords, no_notes, no_totp),
        Cmd::Check { json, breach } => run_check(&home, json, breach),
        Cmd::Merge { file, json } => merge(&home, &file, json),
        Cmd::Run { env, why, command } => run_with(&home, &env, why, &command),
        Cmd::Passwd => passwd(&home),
        Cmd::RecoveryKey => new_recovery(&home),
        Cmd::Recover { pieces } => recover(&home, pieces),
        Cmd::EmergencyKit { people, need, out } => emergency_kit(&home, people, need, out),
        Cmd::Activity { item, json } => show_activity(&home, item, json),
        Cmd::ShareKey => {
            let vault = home.unlocked()?;
            let public = presto_core::share::identity(&vault)?.public();
            println!("{}", presto_core::share::encode_public(&public)?);
            eprintln!("Check: {}", presto_core::share::fingerprint(&public)?);
            Ok(())
        }
        Cmd::Share {
            item,
            to,
            from,
            out,
        } => {
            let vault = home.unlocked()?;
            let id = vault.find(&item)?;
            let it = vault.get(&id)?;
            let key_text = if std::path::Path::new(&to).is_file() {
                std::fs::read_to_string(&to)?
            } else {
                to
            };
            let public = presto_core::share::decode_public(&key_text)?;
            let check = presto_core::share::fingerprint(&public)?;
            ask::person(
                &home,
                vault.doc(),
                &format!("Sharing \"{}\" with the key {check}", it.title),
            )?;
            let me = presto_core::share::identity(&vault)?;
            let text = presto_core::share::seal_item(&me, &from, &public, &it)?;
            home::write_private(&out, text.as_bytes())?;
            let _ = presto_local::activity::note(
                &home,
                &ask::who(),
                &id,
                &it.title,
                "share",
                Some(&check),
            );
            println!("Sealed \"{}\" for {check} in {}", it.title, out.display());
            println!("Only that vault can open it. Send the file any way you like.");
            Ok(())
        }
        Cmd::Receive { file, json } => {
            let mut vault = home.unlocked()?;
            let text = std::fs::read_to_string(&file)?;
            let me = presto_core::share::identity(&vault)?;
            let got = presto_core::share::open_item(&me, &text)?;
            let sender = presto_core::share::decode_public(&got.from_key)?;
            let check = presto_core::share::fingerprint(&sender)?;
            ask::approve(
                &home,
                &format!(
                    "Add \"{}\" shared by {} (key {check})?",
                    got.item.title, got.from
                ),
            )?;
            let mut item = got.item.clone();
            if !item.tags.iter().any(|t| t == "shared") {
                item.tags.push("shared".into());
            }
            let now = presto_local::now_ms();
            let id = vault.add(item, now)?;
            home.save(&mut vault)?;
            let title = got.item.title.clone();
            let _ = presto_local::activity::note(
                &home,
                &ask::who(),
                &id,
                &title,
                "receive",
                Some(&got.from),
            );
            if json {
                println!(
                    "{}",
                    serde_json::to_string(
                        &json!({"id": id, "title": title, "from": got.from, "check": check})
                    )?
                );
            } else {
                println!(
                    "{}",
                    style::done(format!("Added \"{title}\" from {} (key {check})", got.from))
                );
            }
            Ok(())
        }
        Cmd::Fill { item, why } => {
            let agent = ask::agent();
            let mut client = presto_bridge::client::Client::connect(&home.dir, agent.as_deref())?;
            let mut req = json!({ "op": "agent-fill", "item": item });
            if let Some(w) = why {
                req["why"] = json!(w);
            }
            let reply = client.call(req)?;
            println!(
                "{}",
                serde_json::to_string(&json!({
                    "filled": true,
                    "title": reply["title"],
                    "url": reply["url"],
                }))?
            );
            Ok(())
        }
        Cmd::Config { key, value, json } => {
            let (action, args) = match (&key, &value) {
                (None, _) => ("config.list", json!([])),
                (Some(k), None) => ("config.get", json!([k])),
                (Some(k), Some(v)) => ("config.set", json!([k, v])),
            };
            let reply = app_call(&home, action, args)?;
            if json {
                let mut out = reply;
                if let Some(o) = out.as_object_mut() {
                    o.remove("id");
                    o.remove("ok");
                }
                println!("{}", serde_json::to_string(&out)?);
            } else if key.is_none() {
                for s in reply["settings"].as_array().into_iter().flatten() {
                    print_setting(s);
                }
            } else {
                print_setting(&reply);
            }
            Ok(())
        }
        Cmd::Do { action, args, json } => {
            let reply = app_call(&home, &action, json!(args))?;
            let mut out = reply;
            if let Some(o) = out.as_object_mut() {
                o.remove("id");
                o.remove("ok");
            }
            if json {
                println!("{}", serde_json::to_string(&out)?);
            } else if out.as_object().is_some_and(|o| !o.is_empty()) {
                println!("{}", serde_json::to_string_pretty(&out)?);
            } else {
                println!("{}", style::done("Done."));
            }
            Ok(())
        }
        Cmd::Actions { json } => {
            let reply = app_call(&home, "actions", json!([]))?;
            if json {
                println!("{}", serde_json::to_string(&reply["actions"])?);
            } else {
                for a in reply["actions"].as_array().into_iter().flatten() {
                    let name = format!(
                        "{} {}",
                        a["name"].as_str().unwrap_or(""),
                        a["args"].as_str().unwrap_or("")
                    );
                    println!(
                        "{:<36} {}",
                        style::bold(name.trim_end()),
                        style::dim(a["about"].as_str().unwrap_or(""))
                    );
                }
            }
            Ok(())
        }
        Cmd::InstallBrowser { bridge } => install_browser(bridge),
        Cmd::Generate(_) | Cmd::ClearClipboard { .. } => unreachable!(),
    }
}

fn generate(g: &GenArgs) -> Result<Zeroizing<String>> {
    Ok(match g.words {
        Some(words) => generator::passphrase(&PassphraseRules {
            words,
            separator: g.separator.clone(),
            capitalize: true,
            number: g.number,
        })?,
        None => generator::password(&PasswordRules {
            length: g.length,
            upper: !g.no_upper,
            lower: !g.no_lower,
            digits: !g.no_digits,
            symbols: !g.no_symbols,
            ..Default::default()
        })?,
    })
}

fn kit_path(home: &Home, kit: Option<PathBuf>, vault_id: &str) -> PathBuf {
    kit.unwrap_or_else(|| {
        let dir = if home.store.is_test() {
            home.dir.clone()
        } else {
            dirs::download_dir().unwrap_or_else(|| home.dir.clone())
        };
        dir.join(format!("presto-recovery-kit-{}.txt", &vault_id[..6]))
    })
}

fn print_words(words: &RecoveryKey) {
    for (i, w) in words.words().iter().enumerate() {
        print!(
            "{} {}",
            style::dim(format!("{:02}.", i + 1)),
            style::bold(format!("{w:<10}"))
        );
        if i % 3 == 2 {
            println!();
        }
    }
}

fn init(home: &mut Home, kit: Option<PathBuf>) -> Result<()> {
    if home.exists() {
        bail!(
            "there is already a vault at {}",
            home.vault_path().display()
        );
    }
    if ask::agent().is_some() && !home.store.is_test() {
        bail!("making a vault needs the person: ask them to run `presto init` in a terminal");
    }
    style::banner(&[
        style::bold("Set up Presto"),
        "Your vault password encrypts everything before it is saved.".into(),
    ]);
    let pw = ask::new_password(home)?;
    let created = Vault::create(&pw, &home.device.device_id, now_ms())?;
    let vault = created.vault;
    home.write_new(&vault)?;
    home.keep_secret_key(vault.vault_id(), &created.secret_key)?;
    if home.vault_override.is_some() {
        home.device.vault = Some(std::fs::canonicalize(home.vault_path())?);
        home.save_device()?;
    }
    let kit = kit_path(home, kit, vault.vault_id());
    home::write_private(
        &kit,
        created
            .recovery
            .file(Some(&created.secret_key), vault.vault_id())
            .as_bytes(),
    )?;
    let until = home.keep_session(&vault, None)?;
    println!();
    println!(
        "Your recovery key. If you lose it, nobody can reset your password or recover the vault."
    );
    println!();
    print_words(&created.recovery);
    println!();
    println!(
        "Secret key (needed with your password on a new device): {}",
        created.secret_key.display().as_str()
    );
    println!();
    println!("Saved both to {} (only you can read it).", kit.display());
    println!("Print it or move it somewhere outside this device, then delete it here.");
    println!();
    println!(
        "{}",
        style::done(format!(
            "Your vault is ready at {}. Unlocked; locks {}.",
            home.vault_path().display(),
            when(until)
        ))
    );
    Ok(())
}

fn join(home: &mut Home, path: PathBuf, recovery: bool) -> Result<()> {
    let path =
        std::fs::canonicalize(&path).with_context(|| format!("no vault at {}", path.display()))?;
    let folder = path.is_dir().then(|| path.clone());
    let doc = match &folder {
        Some(root) => {
            let ids = presto_core::sync::vaults_in(root);
            let id = match ids.as_slice() {
                [one] => one.clone(),
                [] => bail!("no Presto vault in {}", root.display()),
                many => bail!("{} has several vaults: {}", root.display(), many.join(", ")),
            };
            if home.vault_path().exists() {
                let local = home.read_doc()?;
                if local.vault_id() != id {
                    bail!(
                        "this device already has another vault at {}",
                        home.vault_path().display()
                    );
                }
            }
            presto_core::sync::first_doc(root, &id)?
        }
        None => {
            home.vault_override = Some(path.clone());
            home.read_doc()?
        }
    };
    let vault = if recovery {
        let words = ask::secret_line(home, "Recovery key (12 words): ")?;
        let rk = RecoveryKey::parse(&words)?;
        Vault::recover(doc, &rk, &home.device.device_id)?
    } else {
        let sk = match home.secret_key(doc.vault_id())? {
            Some(sk) => sk,
            None => SecretKey::parse(&ask::secret_line(home, "Secret key (P1-...): ")?)?,
        };
        let pw = ask::password(home, "Vault password: ")?;
        let v = Vault::unlock(doc, &pw, &sk, &home.device.device_id)?;
        home.keep_secret_key(v.vault_id(), &sk)?;
        v
    };
    let mut vault = vault;
    match folder {
        Some(root) => {
            home.vault_override = None;
            home.device.vault = None;
            home.device.sync = Some(root);
            home.save_device()?;
            home.sync_now(&mut vault)?;
        }
        None => {
            home.device.vault = Some(path);
            home.save_device()?;
        }
    }
    let until = home.keep_session(&vault, None)?;
    if recovery && home.secret_key(vault.vault_id())?.is_none() {
        println!(
            "Opened with the recovery key. Run `presto recover` to set a password for this device."
        );
    }
    println!(
        "This device now uses {}. Unlocked; locks {}.",
        home.vault_path().display(),
        when(until)
    );
    Ok(())
}

fn status(home: &Home, as_json: bool) -> Result<()> {
    let path = home.vault_path();
    let doc = if path.exists() {
        Some(home.read_doc()?)
    } else {
        None
    };
    let session = match &doc {
        Some(d) => home.session(d)?,
        None => None,
    };
    let v = json!({
        "vault": path,
        "exists": doc.is_some(),
        "vaultId": doc.as_ref().map(|d| d.vault_id().to_owned()),
        "items": doc.as_ref().map(|d| d.live_ids().count()),
        "locked": session.is_none(),
        "locksAt": session.as_ref().map(|s| s.1),
        "secretKeyOnDevice": match &doc { Some(d) => home.secret_key(d.vault_id())?.is_some(), None => false },
        "device": home.device.device_id,
        "autoLockMinutes": home.device.auto_lock_minutes,
        "agent": ask::agent(),
    });
    if as_json {
        println!("{}", serde_json::to_string_pretty(&v)?);
        return Ok(());
    }
    match doc {
        None => println!("No vault yet at {}. Run `presto init`.", path.display()),
        Some(d) => {
            println!("{}  {}", style::dim("Vault "), path.display());
            println!("{}  {}", style::dim("Items "), d.live_ids().count());
            match session {
                Some((_, until)) => println!(
                    "{}  {}",
                    style::dim("Status"),
                    style::green(format!("Unlocked, locks {}", when(until)))
                ),
                None => println!("{}  Locked", style::dim("Status")),
            }
        }
    }
    Ok(())
}

fn hidden_from_agents(item: &Item) -> bool {
    ask::agent().is_some() && item.access_for(Access::Unlocked) == Access::Never
}

fn overview(id: &str, item: &Item) -> Value {
    let show_values = !item.kind.sensitive();
    let fields: Vec<Value> = item
        .fields
        .iter()
        .map(|(k, v)| {
            let secret = item.is_secret(k);
            let mut f = json!({ "label": k, "secret": secret });
            if !secret && show_values && !v.is_empty() {
                f["value"] = json!(v);
            }
            f
        })
        .collect();
    json!({
        "id": id,
        "type": item.kind.name(),
        "title": item.title,
        "sites": item.sites(),
        "fields": fields,
        "totp": item.totp.is_some(),
        "notes": !item.notes.is_empty(),
        "favorite": item.favorite,
        "folder": item.folder,
        "tags": item.tags,
        "access": match item.access_for(Access::Unlocked) { Access::Always => "always", Access::Unlocked => "unlocked", Access::Never => "never" },
        "createdAt": item.created_at,
        "updatedAt": item.updated_at,
    })
}

fn matches(item: &Item, q: &str) -> bool {
    let q = q.to_lowercase();
    item.title.to_lowercase().contains(&q)
        || item.sites().iter().any(|s| s.to_lowercase().contains(&q))
        || item.tags.iter().any(|t| t.to_lowercase().contains(&q))
        || item
            .folder
            .as_deref()
            .is_some_and(|f| f.to_lowercase().contains(&q))
}

fn list(home: &Home, query: Option<String>, kind: Option<String>, as_json: bool) -> Result<()> {
    let vault = home.unlocked()?;
    let kind = kind
        .map(|k| ItemType::parse(&k).ok_or_else(|| anyhow!("unknown type {k}")))
        .transpose()?;
    let mut rows = Vec::new();
    let mut unreadable = 0;
    for (id, item) in vault.items() {
        let Ok(item) = item else {
            unreadable += 1;
            continue;
        };
        if hidden_from_agents(&item)
            || kind.is_some_and(|k| item.kind != k)
            || query.as_deref().is_some_and(|q| !matches(&item, q))
        {
            continue;
        }
        rows.push((id, item));
    }
    rows.sort_by_key(|a| a.1.title.to_lowercase());
    if as_json {
        let items: Vec<Value> = rows.iter().map(|(id, i)| overview(id, i)).collect();
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({ "items": items, "unreadable": unreadable }))?
        );
        return Ok(());
    }
    if rows.is_empty() {
        println!(
            "{}",
            if query.is_some() || kind.is_some() {
                "No items found."
            } else {
                "Your vault is empty. Import passwords with `presto import <file.csv>`."
            }
        );
    }
    for (id, i) in &rows {
        let site = i.sites().first().map(|s| s.to_string()).unwrap_or_default();
        println!(
            "{} {} {} {}",
            style::dim(format!("{:<24}", &id[..id.len().min(22)])),
            style::dim(format!("{:<16}", i.kind.name())),
            style::bold(format!("{:<32}", i.title)),
            site
        );
    }
    if unreadable > 0 {
        eprintln!("{unreadable} items could not be opened.");
    }
    Ok(())
}

fn find_for(home: &Home, vault: &Vault, query: &str) -> Result<(String, Item)> {
    let _ = home;
    let id = vault.find(query)?;
    let item = vault.get(&id)?;
    if hidden_from_agents(&item) {
        bail!(
            "agents may not use \"{}\" (its agent access is Never)",
            item.title
        );
    }
    Ok((id, item))
}

fn show(home: &Home, query: &str, as_json: bool) -> Result<()> {
    let vault = home.unlocked()?;
    let (id, item) = find_for(home, &vault, query)?;
    let v = overview(&id, &item);
    if as_json {
        println!("{}", serde_json::to_string_pretty(&v)?);
        return Ok(());
    }
    println!(
        "{}  {}",
        style::bold(&item.title),
        style::dim(format!("({})", item.kind.name()))
    );
    println!("{}{id}", style::dim(format!("{:<25}", "id")));
    for s in item.sites() {
        println!("{}{s}", style::dim(format!("{:<25}", "site")));
    }
    for f in v["fields"].as_array().into_iter().flatten() {
        let label = f["label"].as_str().unwrap_or_default();
        let value = f["value"].as_str().unwrap_or("••••••••");
        println!("{}{value}", style::dim(format!("{label:<25}")));
    }
    if item.totp.is_some() {
        println!("{}••••••", style::dim(format!("{:<25}", "one-time code")));
    }
    if !item.notes.is_empty() {
        println!(
            "{}{}",
            style::dim(format!("{:<25}", "notes")),
            style::dim(format!("hidden; `presto reveal {id} notes`"))
        );
    }
    Ok(())
}

fn pick_value(item: &Item, field: Option<&str>) -> Result<(String, Zeroizing<String>)> {
    match field {
        Some(f) if f.eq_ignore_ascii_case("notes") => {
            Ok(("notes".into(), Zeroizing::new(item.notes.clone())))
        }
        Some(f) => {
            let label = item
                .label(f)
                .ok_or_else(|| anyhow!("{} has no field {f}", item.title))?
                .to_owned();
            let v = Zeroizing::new(item.fields[&label].clone());
            Ok((label, v))
        }
        None => {
            let label = item
                .password_field()
                .map(str::to_owned)
                .or_else(|| {
                    item.fields
                        .iter()
                        .find(|(k, v)| item.is_secret(k) && !v.is_empty())
                        .map(|(k, _)| k.clone())
                })
                .ok_or_else(|| anyhow!("{} has no secret field; name one", item.title))?;
            let v = Zeroizing::new(item.fields[&label].clone());
            Ok((label, v))
        }
    }
}

fn reveal(home: &Home, query: &str, field: Option<String>) -> Result<()> {
    let vault = home.unlocked()?;
    let (id, item) = find_for(home, &vault, query)?;
    ask::person(home, vault.doc(), "Showing secret values")?;
    match field {
        Some(f) => {
            let (_, v) = pick_value(&item, Some(&f))?;
            println!("{}", v.as_str());
        }
        None => {
            for (k, v) in &item.fields {
                println!("{k:<24} {v}");
            }
            if !item.notes.is_empty() {
                println!("notes\n{}", item.notes);
            }
        }
    }
    activity::note(home, &ask::who(), &id, &item.title, "reveal", None)
}

fn copy(home: &Home, query: &str, field: Option<String>) -> Result<()> {
    let vault = home.unlocked()?;
    let (id, item) = find_for(home, &vault, query)?;
    let (label, value) = pick_value(&item, field.as_deref())?;
    ask::person(home, vault.doc(), "Copying a secret")?;
    set_clipboard(&value)?;
    let exe = std::env::current_exe()?;
    let mut child = std::process::Command::new(exe)
        .args(["__clear-clipboard", "30"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()?;
    child
        .stdin
        .take()
        .context("clipboard helper")?
        .write_all(value.as_bytes())?;
    println!(
        "Copied {label} of {}. It is cleared from the clipboard in 30 seconds.",
        item.title
    );
    activity::note(home, &ask::who(), &id, &item.title, "copy", None)
}

fn set_clipboard(value: &str) -> Result<()> {
    let mut child = std::process::Command::new("pbcopy")
        .stdin(std::process::Stdio::piped())
        .spawn()
        .context("pbcopy")?;
    child
        .stdin
        .take()
        .context("pbcopy")?
        .write_all(value.as_bytes())?;
    child.wait()?;
    Ok(())
}

fn clear_clipboard(seconds: u64) -> Result<()> {
    let mut value = Zeroizing::new(String::new());
    std::io::stdin().read_to_string(&mut value)?;
    std::thread::sleep(std::time::Duration::from_secs(seconds));
    let now = std::process::Command::new("pbpaste").output()?;
    let now = Zeroizing::new(now.stdout);
    if presto_core::crypto::ct_eq(&now, value.as_bytes()) {
        set_clipboard("")?;
    }
    Ok(())
}

fn split_set(s: &str) -> Result<(String, String)> {
    let (k, v) = s
        .split_once('=')
        .ok_or_else(|| anyhow!("--set takes LABEL=VALUE, got {s}"))?;
    if k.trim().is_empty() {
        bail!("--set needs a label");
    }
    Ok((k.trim().to_owned(), v.to_owned()))
}

fn apply(home: &Home, item: &mut Item, e: &EditArgs, now: u64) -> Result<Vec<String>> {
    let mut changed = Vec::new();
    for u in &e.urls {
        if item.url.is_empty() {
            item.url = u.clone();
        } else if !item.sites().contains(&u.as_str()) {
            item.urls.push(u.clone());
        }
        changed.push("website".to_owned());
    }
    for s in &e.set {
        let (k, v) = split_set(s)?;
        if item.is_secret(&k) || e.secret.iter().any(|x| x.eq_ignore_ascii_case(&k)) {
            eprintln!(
                "warning: {k} is secret; prefer --ask {k} or --stdin {k} so it stays out of shell history"
            );
        }
        if presto_core::item::is_password_name(&k) {
            item.set_password(v, now);
        } else {
            item.set(&k, v);
        }
        changed.push(k);
    }
    for k in &e.ask {
        let v = ask::secret_line(home, &format!("{k}: "))?;
        if presto_core::item::is_password_name(k) {
            item.set_password(v.as_str(), now);
        } else {
            item.set(k, v.as_str());
        }
        changed.push(k.clone());
    }
    if let Some(k) = &e.stdin {
        let mut v = Zeroizing::new(String::new());
        std::io::stdin().read_to_string(&mut v)?;
        let v = v.trim_end_matches(['\n', '\r']);
        if presto_core::item::is_password_name(k) {
            item.set_password(v, now);
        } else {
            item.set(k, v);
        }
        changed.push(k.clone());
    }
    if let Some(label) = &e.generate {
        let value = match e.words {
            Some(words) => generator::passphrase(&PassphraseRules {
                words,
                ..Default::default()
            })?,
            None => generator::password(&PasswordRules::default())?,
        };
        if label.is_empty() || presto_core::item::is_password_name(label) {
            item.set_password(value.as_str(), now);
        } else {
            item.set(label, value.as_str());
            if !item.is_secret(label) {
                item.secret.push(label.clone());
            }
        }
        changed.push(format!(
            "{} (generated)",
            if label.is_empty() { "password" } else { label }
        ));
    }
    for k in &e.secret {
        let label = item
            .label(k)
            .map(str::to_owned)
            .unwrap_or_else(|| k.clone());
        if !item.secret.iter().any(|s| s.eq_ignore_ascii_case(&label)) {
            item.secret.push(label);
        }
    }
    if e.totp_ask {
        let t = ask::secret_line(home, "2FA key or otpauth:// link: ")?;
        totp::Totp::parse(&t)?;
        item.totp = Some(t.to_string());
        changed.push("one-time code".into());
    }
    if let Some(n) = &e.notes {
        item.notes = n.clone();
        changed.push("notes".into());
    }
    for t in &e.tags {
        if !item.tags.contains(t) {
            item.tags.push(t.clone());
        }
    }
    if let Some(f) = &e.folder {
        item.folder = if f.is_empty() { None } else { Some(f.clone()) };
    }
    if let Some(f) = e.favorite {
        item.favorite = f;
    }
    if let Some(a) = &e.access {
        item.access =
            Some(Access::parse(a).ok_or_else(|| anyhow!("access is always, unlocked or never"))?);
        changed.push("agent access".into());
    }
    Ok(changed)
}

fn add(home: &Home, kind: &str, title: &str, e: EditArgs) -> Result<()> {
    let kind = ItemType::parse(kind).ok_or_else(|| anyhow!("unknown type {kind}"))?;
    let mut vault = home.unlocked()?;
    let now = now_ms();
    let mut item = Item::new(kind, title);
    if ask::agent().is_some()
        && e.access
            .as_deref()
            .is_some_and(|a| Access::parse(a) == Some(Access::Always))
    {
        bail!("only a person can set agent access to always");
    }
    apply(home, &mut item, &e, now)?;
    let id = vault.add(item, now)?;
    home.save(&mut vault)?;
    let item = vault.get(&id)?;
    activity::note(
        home,
        &ask::who(),
        &id,
        &item.title,
        "save",
        e.why.as_deref(),
    )?;
    println!(
        "{}",
        serde_json::to_string(&json!({ "saved": id, "title": item.title }))?
    );
    Ok(())
}

fn edit_item(
    home: &Home,
    query: &str,
    title: Option<String>,
    remove: Vec<String>,
    e: EditArgs,
) -> Result<()> {
    let mut vault = home.unlocked()?;
    let (id, mut item) = find_for(home, &vault, query)?;
    let now = now_ms();
    if ask::agent().is_some() && e.access.is_some() {
        bail!("only a person can change an item's agent access");
    }
    let mut changed = apply(home, &mut item, &e, now)?;
    if let Some(t) = title {
        item.title = t;
        changed.push("title".into());
    }
    for r in &remove {
        if !item.remove(r) {
            bail!("{} has no field {r}", item.title);
        }
        changed.push(format!("{r} (removed)"));
    }
    if !remove.is_empty() {
        ask::approve(
            home,
            &format!("Remove {} from \"{}\".", remove.join(", "), item.title),
        )?;
    }
    let title = item.title.clone();
    vault.update(&id, item, now)?;
    home.save(&mut vault)?;
    activity::note(home, &ask::who(), &id, &title, "save", e.why.as_deref())?;
    println!(
        "{}",
        serde_json::to_string(&json!({ "saved": id, "title": title, "changed": changed }))?
    );
    Ok(())
}

fn remove(home: &Home, queries: &[String], why: Option<String>) -> Result<()> {
    if queries.is_empty() {
        bail!("name the items to delete");
    }
    let mut vault = home.unlocked()?;
    let mut doomed = Vec::new();
    for q in queries {
        let (id, item) = find_for(home, &vault, q)?;
        if !doomed.iter().any(|(i, _): &(String, String)| *i == id) {
            doomed.push((id, item.title.clone()));
        }
    }
    let names: Vec<String> = doomed.iter().map(|(_, t)| format!("• {t}")).collect();
    let reason = why
        .as_deref()
        .map(|w| format!("\nWhy: {w}"))
        .unwrap_or_default();
    ask::approve(
        home,
        &format!(
            "Delete {} item(s):\n{}{reason}",
            doomed.len(),
            names.join("\n")
        ),
    )?;
    let now = now_ms();
    for (id, _) in &doomed {
        vault.delete(id, now)?;
    }
    home.save(&mut vault)?;
    for (id, title) in &doomed {
        activity::note(home, &ask::who(), id, title, "delete", why.as_deref())?;
    }
    println!(
        "{}",
        serde_json::to_string(
            &json!({ "deleted": doomed.iter().map(|(i, t)| json!({"id": i, "title": t})).collect::<Vec<_>>() })
        )?
    );
    Ok(())
}

fn import(home: &Home, file: &std::path::Path, dry_run: bool, as_json: bool) -> Result<()> {
    let text = Zeroizing::new(
        std::fs::read_to_string(file).with_context(|| format!("reading {}", file.display()))?,
    );
    let mut vault = home.unlocked()?;
    let now = now_ms();
    let existing: Vec<Item> = vault
        .items()
        .into_iter()
        .filter_map(|(_, i)| i.ok())
        .collect();
    let plan = io::plan_import(&text, now, &existing)?;
    let summary = json!({
        "source": plan.source,
        "new": plan.items.len(),
        "skipped": plan.skipped,
        "titles": plan.items.iter().map(|i| i.title.clone()).collect::<Vec<_>>(),
    });
    if dry_run || plan.items.is_empty() {
        if as_json {
            println!("{}", serde_json::to_string_pretty(&summary)?);
        } else {
            println!(
                "{} new item(s) from {}, {} skipped.",
                plan.items.len(),
                plan.source,
                plan.skipped.len()
            );
            for s in &plan.skipped {
                println!("  skipped row {} {}: {}", s.row, s.title, s.reason);
            }
        }
        return Ok(());
    }
    ask::approve(
        home,
        &format!(
            "Import {} item(s) from {} ({}). {} skipped; nothing already saved is changed.",
            plan.items.len(),
            plan.source,
            file.display(),
            plan.skipped.len()
        ),
    )?;
    let count = plan.items.len();
    for item in plan.items {
        vault.add(item, now)?;
    }
    home.save(&mut vault)?;
    activity::note(
        home,
        &ask::who(),
        "-",
        &format!("{count} items from {}", plan.source),
        "import",
        None,
    )?;
    if as_json {
        println!("{}", serde_json::to_string_pretty(&summary)?);
    } else {
        println!("Imported {count} item(s) from {}.", plan.source);
        for s in &plan.skipped {
            println!("  skipped row {} {}: {}", s.row, s.title, s.reason);
        }
        println!(
            "Delete {} once you no longer need it; it is not encrypted.",
            file.display()
        );
    }
    Ok(())
}

fn export(
    home: &Home,
    file: &std::path::Path,
    format: &str,
    no_passwords: bool,
    no_notes: bool,
    no_totp: bool,
) -> Result<()> {
    let vault = home.unlocked()?;
    ask::person(home, vault.doc(), "Exporting the vault")?;
    let items: Vec<Item> = vault
        .items()
        .into_iter()
        .filter_map(|(_, i)| i.ok())
        .collect();
    let opts = io::ExportOptions {
        passwords: !no_passwords,
        notes: !no_notes,
        totp: !no_totp,
    };
    let text = match format {
        "csv" => io::export_csv(&items, opts),
        "json" => io::export_json(&items, opts),
        other => bail!("format is csv or json, not {other}"),
    };
    home::write_private(file, text.as_bytes())?;
    activity::note(
        home,
        &ask::who(),
        "-",
        &format!("{} items to {}", items.len(), file.display()),
        "export",
        None,
    )?;
    println!(
        "Exported {} item(s) to {}. The file is not encrypted: keep it safe and delete it when done.",
        items.len(),
        file.display()
    );
    Ok(())
}

fn pwned_range_online(prefix: &str) -> std::result::Result<String, String> {
    let base = std::env::var("PRESTO_PWNED_URL")
        .unwrap_or_else(|_| "https://api.pwnedpasswords.com/range/".into());
    let mut res = ureq::get(format!("{base}{prefix}"))
        .header("Add-Padding", "true")
        .header("User-Agent", "Presto password manager")
        .call()
        .map_err(|e| format!("leak check failed: {e}"))?;
    res.body_mut()
        .read_to_string()
        .map_err(|e| format!("leak check failed: {e}"))
}

fn run_check(home: &Home, as_json: bool, breach: bool) -> Result<()> {
    let vault = home.unlocked()?;
    let items: Vec<(String, Item)> = vault
        .items()
        .into_iter()
        .filter_map(|(id, i)| i.ok().map(|i| (id, i)))
        .filter(|(_, i)| !hidden_from_agents(i))
        .collect();
    let mut findings = check::check(&items, now_ms());
    if breach {
        let found = if let Ok(dir) = std::env::var("PRESTO_PWNED_DIR")
            && home.store.is_test()
        {
            check::breached(&items, |p| {
                Ok(std::fs::read_to_string(std::path::Path::new(&dir).join(p)).unwrap_or_default())
            })
        } else {
            check::breached(&items, pwned_range_online)
        };
        findings.extend(found.map_err(|e| anyhow::anyhow!(e))?);
    }
    let title = |id: &str| {
        items
            .iter()
            .find(|(i, _)| i == id)
            .map(|(_, it)| it.title.clone())
            .unwrap_or_default()
    };
    if as_json {
        let out: Vec<Value> = findings
            .iter()
            .map(|f| json!({ "problem": f.problem, "detail": f.detail, "items": f.items.iter().map(|i| json!({"id": i, "title": title(i)})).collect::<Vec<_>>() }))
            .collect();
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({ "findings": out, "checked": items.len() }))?
        );
        return Ok(());
    }
    if findings.is_empty() {
        println!("Checked {} items. Nothing to fix.", items.len());
    }
    for f in &findings {
        let names: Vec<String> = f.items.iter().map(|i| title(i)).collect();
        println!(
            "{:<10} {:<40} {}",
            serde_json::to_value(&f.problem)?
                .as_str()
                .unwrap_or_default(),
            names.join(", "),
            f.detail
        );
    }
    Ok(())
}

fn merge(home: &Home, file: &std::path::Path, as_json: bool) -> Result<()> {
    let other = presto_core::Doc::from_json(&std::fs::read_to_string(file)?)?;
    let mut vault = home.unlocked()?;
    let report = vault.merge(&other)?;
    home.save(&mut vault)?;
    if as_json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!(
            "{} added, {} updated, {} deleted{}.",
            report.added,
            report.updated,
            report.deleted,
            if report.keyring { ", keys updated" } else { "" }
        );
        if !report.rejected.is_empty() {
            println!(
                "{} entries were refused: they were not made with this vault's key.",
                report.rejected.len()
            );
        }
    }
    Ok(())
}

fn run_with(home: &Home, env: &[String], why: Option<String>, command: &[String]) -> Result<()> {
    let vault = home.unlocked();
    let resolve = |q: &str| -> Result<(String, Item)> {
        match &vault {
            Ok(v) => find_for(home, v, q),
            Err(e) => match home.always_item(q)? {
                Some(hit) => Ok(hit),
                None => Err(anyhow!("{e:#}")),
            },
        }
    };
    let mut vars: Vec<(String, Zeroizing<String>, String, String)> = Vec::new();
    for spec in env {
        let (name, target) = spec
            .split_once('=')
            .ok_or_else(|| anyhow!("--env takes NAME=ITEM[/FIELD]"))?;
        let (q, field) = match target.rsplit_once('/') {
            Some((q, f)) if resolve(q).is_ok() => (q, Some(f)),
            _ => (target, None),
        };
        let (id, item) = resolve(q)?;
        let (label, value) = pick_value(&item, field)?;
        vars.push((
            name.to_owned(),
            value,
            id,
            format!("{} / {label}", item.title),
        ));
    }
    let used: Vec<String> = vars
        .iter()
        .map(|(n, _, _, what)| format!("• {n} ← {what}"))
        .collect();
    let reason = why
        .as_deref()
        .map(|w| format!("\nWhy: {w}"))
        .unwrap_or_default();
    ask::approve(
        home,
        &format!(
            "Run `{}` with:\n{}{reason}",
            command.join(" "),
            used.join("\n")
        ),
    )?;
    let mut cmd = std::process::Command::new(&command[0]);
    cmd.args(&command[1..]);
    for (name, value, _, _) in &vars {
        cmd.env(name, value.as_str());
    }
    for (_, _, id, what) in &vars {
        activity::note(home, &ask::who(), id, what, "run", why.as_deref())?;
    }
    let status = cmd
        .status()
        .with_context(|| format!("running {}", command[0]))?;
    std::process::exit(status.code().unwrap_or(1));
}

fn passwd(home: &Home) -> Result<()> {
    let doc = home.read_doc()?;
    let sk = home
        .secret_key(doc.vault_id())?
        .ok_or_else(|| anyhow!("this device has no secret key; use `presto recover`"))?;
    let current = ask::password(home, "Current vault password: ")?;
    let mut vault = Vault::unlock(doc, &current, &sk, &home.device.device_id)?;
    let new = if home.store.is_test() {
        Zeroizing::new(
            std::env::var("PRESTO_TEST_NEW_PASSWORD").context("PRESTO_TEST_NEW_PASSWORD")?,
        )
    } else {
        ask::new_password(home)?
    };
    vault.change_password(&new, &sk, now_ms())?;
    home.save(&mut vault)?;
    println!(
        "Vault password changed. Other devices use the new password the next time they unlock."
    );
    Ok(())
}

fn new_recovery(home: &Home) -> Result<()> {
    let doc = home.read_doc()?;
    let sk = home
        .secret_key(doc.vault_id())?
        .ok_or_else(|| anyhow!("this device has no secret key"))?;
    let pw = ask::password(
        home,
        "Enter your vault password to change the recovery key: ",
    )?;
    let mut vault = Vault::unlock(doc, &pw, &sk, &home.device.device_id)?;
    let fresh = vault.new_recovery(now_ms())?;
    println!("Your new recovery key. The previous key stops working once you confirm.");
    println!();
    print_words(&fresh);
    println!();
    let words = fresh.words();
    let picks = [1usize, 6, 11].map(|i| i.min(words.len() - 1));
    for i in picks {
        let typed = ask::line(home, &format!("Word {:02}: ", i + 1))?;
        if !home.store.is_test() && typed.trim().to_lowercase() != words[i] {
            bail!("those words don't match your new recovery key; nothing changed");
        }
    }
    home.save(&mut vault)?;
    let kit = kit_path(home, None, vault.vault_id());
    home::write_private(&kit, fresh.file(Some(&sk), vault.vault_id()).as_bytes())?;
    println!(
        "Recovery key updated. Your previous key no longer works. Saved to {}.",
        kit.display()
    );
    Ok(())
}

fn recover(home: &Home, pieces: bool) -> Result<()> {
    let doc = home.read_doc()?;
    let rk = if pieces {
        let first = ask::secret_line(home, "Piece 1 (PS-...): ")?;
        let need = presto_core::shamir::Share::decode(&first)?.need;
        let mut all = vec![first];
        for i in 2..=need {
            all.push(ask::secret_line(home, &format!("Piece {i}: "))?);
        }
        let refs: Vec<&str> = all.iter().map(|p| p.as_str()).collect();
        presto_core::shamir::recovery_from(&refs)?
    } else {
        let words = ask::secret_line(home, "Recovery key (12 words, or paste the kit): ")?;
        RecoveryKey::parse(&words)?
    };
    let mut vault = Vault::recover(doc, &rk, &home.device.device_id)?;
    let (sk, fresh) = match home.secret_key(vault.vault_id())? {
        Some(sk) => (sk, false),
        None => (SecretKey::generate(), true),
    };
    let pw = if home.store.is_test() {
        Zeroizing::new(
            std::env::var("PRESTO_TEST_NEW_PASSWORD").context("PRESTO_TEST_NEW_PASSWORD")?,
        )
    } else {
        ask::new_password(home)?
    };
    vault.change_password(&pw, &sk, now_ms())?;
    home.save(&mut vault)?;
    home.keep_secret_key(vault.vault_id(), &sk)?;
    let until = home.keep_session(&vault, None)?;
    if fresh {
        println!("New secret key: {}", sk.display().as_str());
        println!("Your other devices need this secret key with the new password.");
    }
    println!("Vault password updated. Unlocked; locks {}.", when(until));
    Ok(())
}

fn show_activity(home: &Home, item: Option<String>, as_json: bool) -> Result<()> {
    let mut all = activity::read(home)?;
    if let Some(q) = &item {
        let vault = home.unlocked()?;
        let id = vault.find(q)?;
        all.retain(|e| e.item == id);
    }
    if as_json {
        println!("{}", serde_json::to_string_pretty(&all)?);
        return Ok(());
    }
    for e in all.iter().rev().take(50) {
        println!(
            "{:<14} {:<8} {:<28} {:<14} {}",
            e.at,
            e.action,
            e.title,
            e.by,
            e.why.clone().unwrap_or_default()
        );
    }
    Ok(())
}

fn sync_cmd(home: &mut Home, action: Option<SyncCmd>, as_json: bool) -> Result<()> {
    match action {
        Some(SyncCmd::Set { folder }) => {
            std::fs::create_dir_all(&folder)?;
            let folder = std::fs::canonicalize(&folder)?;
            let doc = home.read_doc()?;
            let others = presto_core::sync::vaults_in(&folder);
            if others.iter().any(|v| v != doc.vault_id())
                && !others.contains(&doc.vault_id().to_owned())
            {
                eprintln!(
                    "note: {} also holds other vaults; they are left alone",
                    folder.display()
                );
            }
            home.device.sync = Some(folder.clone());
            home.save_device()?;
            let mut vault = home.unlocked()?;
            home.sync_now(&mut vault)?;
            println!(
                "Syncing through {}. Other devices: `presto join {}`.",
                folder.display(),
                folder.display()
            );
            Ok(())
        }
        Some(SyncCmd::Off) => {
            home.device.sync = None;
            home.save_device()?;
            println!("Sync is off. This vault stays on this device only.");
            Ok(())
        }
        None => {
            let Some(root) = home.device.sync.clone() else {
                println!("Sync is off. Turn it on with `presto sync set <folder>`.");
                return Ok(());
            };
            let doc = home.read_doc()?;
            let session = home.session(&doc)?;
            let Some((vk, _)) = session else {
                bail!("the vault is locked; run `presto unlock`");
            };
            let mut vault = Vault::with_key(doc, vk, &home.device.device_id)?;
            let report = home.sync_now(&mut vault)?.unwrap_or_default();
            if as_json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                let m = &report.merged;
                println!(
                    "Synced with {} device file(s) in {}: {} added, {} updated, {} deleted.",
                    report.devices,
                    root.display(),
                    m.added,
                    m.updated,
                    m.deleted
                );
                if !report.unreadable.is_empty() {
                    println!("Could not read: {}", report.unreadable.join(", "));
                }
            }
            Ok(())
        }
    }
}

fn install_browser(bridge: Option<PathBuf>) -> Result<()> {
    let bridge = match bridge {
        Some(b) => b,
        None => std::env::current_exe()?.with_file_name("presto-bridge"),
    };
    if !bridge.exists() {
        bail!("no presto-bridge at {}", bridge.display());
    }
    let home = dirs::home_dir().context("no home folder")?;
    let done = presto_bridge::install::install_native_hosts(&home, &bridge)?;
    if done.is_empty() {
        println!("No supported browser found.");
    } else {
        println!(
            "Connected: {}. Install the Presto extension in them.",
            done.join(", ")
        );
    }
    Ok(())
}

fn emergency_kit(home: &Home, people: u8, need: u8, out: Option<PathBuf>) -> Result<()> {
    if ask::agent().is_some() {
        bail!("making emergency pieces is for a person only");
    }
    let doc = home.read_doc()?;
    let words = ask::secret_line(home, "Your recovery key (12 words): ")?;
    let rk = RecoveryKey::parse(&words)?;
    Vault::recover(doc.clone(), &rk, &home.device.device_id)?;
    let shares = presto_core::shamir::split_recovery(&rk, need, people)?;
    let dir = out.unwrap_or_else(|| {
        if home.store.is_test() {
            home.dir.clone()
        } else {
            dirs::download_dir().unwrap_or_else(|| home.dir.clone())
        }
    });
    for s in &shares {
        let text = format!(
            "Presto emergency piece {x} of {people}\n\n\
             Someone trusts you with a piece of their Presto vault.\n\
             {need} pieces together can open it, for example if they lose access or cannot.\n\
             One piece alone reveals nothing. Keep it private and offline.\n\
             To use it, the pieces are typed into `presto recover --pieces` on their device.\n\n\
             Vault: {vault}\n\
             Piece: {piece}\n",
            x = s.x,
            vault = doc.vault_id(),
            piece = s.encode().as_str(),
        );
        let path = dir.join(format!("presto-emergency-piece-{}-of-{people}.txt", s.x));
        home::write_private(&path, text.as_bytes())?;
        println!("{}", path.display());
    }
    println!(
        "Give one file to each of {people} people you trust. Any {need} of them together can open the vault."
    );
    println!("If you make a new recovery key later, these pieces stop working.");
    Ok(())
}
