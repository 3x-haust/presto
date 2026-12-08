use std::io::{BufRead, BufReader, Write};

use anyhow::{Result, bail};
use zeroize::Zeroizing;

use presto_local::Home;

pub fn agent() -> Option<String> {
    if let Ok(name) = std::env::var("PRESTO_AGENT")
        && !name.trim().is_empty()
    {
        return Some(name.trim().to_owned());
    }
    if std::env::var("CLAUDECODE").as_deref() == Ok("1") {
        return Some("Claude Code".into());
    }
    None
}

pub fn who() -> String {
    agent().unwrap_or_else(|| "you".into())
}

fn test_answer(home: &Home) -> Option<bool> {
    if !home.store.is_test() {
        return None;
    }
    std::env::var("PRESTO_TEST_APPROVE")
        .ok()
        .map(|v| v == "yes")
}

fn test_line(home: &Home) -> Option<Zeroizing<String>> {
    if !home.store.is_test() {
        return None;
    }
    if let Ok(all) = std::env::var("PRESTO_TEST_LINES") {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let i = NEXT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        return all.lines().nth(i).map(|l| Zeroizing::new(l.to_owned()));
    }
    std::env::var("PRESTO_TEST_LINE").ok().map(Zeroizing::new)
}

fn tty() -> Option<std::fs::File> {
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open("/dev/tty")
        .ok()
}

pub fn password(home: &Home, prompt: &str) -> Result<Zeroizing<String>> {
    if home.store.is_test()
        && let Ok(p) = std::env::var("PRESTO_TEST_PASSWORD")
    {
        return Ok(Zeroizing::new(p));
    }
    if tty().is_none() {
        bail!("this needs the vault password typed by a person in a terminal");
    }
    Ok(Zeroizing::new(rpassword::prompt_password(prompt)?))
}

pub fn new_password(home: &Home) -> Result<Zeroizing<String>> {
    loop {
        let a = password(home, "New vault password (8 or more characters): ")?;
        if let Err(e) = presto_core::vault::check_new_password(&a) {
            if home.store.is_test() {
                bail!(e);
            }
            eprintln!("{e}");
            continue;
        }
        let b = password(home, "Type it again: ")?;
        if *a == *b {
            return Ok(a);
        }
        if home.store.is_test() {
            bail!("passwords do not match");
        }
        eprintln!("Passwords do not match.");
    }
}

pub fn line(home: &Home, prompt: &str) -> Result<Zeroizing<String>> {
    if let Some(v) = test_line(home) {
        return Ok(v);
    }
    let Some(mut t) = tty() else {
        bail!("this needs a person at a terminal");
    };
    write!(t, "{prompt}")?;
    t.flush()?;
    let mut s = Zeroizing::new(String::new());
    BufReader::new(t).read_line(&mut s)?;
    Ok(Zeroizing::new(s.trim().to_owned()))
}

pub fn secret_line(home: &Home, prompt: &str) -> Result<Zeroizing<String>> {
    if let Some(v) = test_line(home) {
        return Ok(v);
    }
    if tty().is_none() {
        bail!("this needs a person at a terminal");
    }
    Ok(Zeroizing::new(rpassword::prompt_password(prompt)?))
}

pub fn approve(home: &Home, what: &str) -> Result<()> {
    if let Some(yes) = test_answer(home) {
        return if yes { Ok(()) } else { bail!("not approved") };
    }
    if presto_local::biometric::available() {
        let by = agent().unwrap_or_else(|| "you".into());
        let reason = format!(
            "approve a change {by} asked for: {}",
            what.replace('\n', " ")
        );
        return if presto_local::biometric::authenticate_or_password(&reason)? {
            Ok(())
        } else {
            bail!("not approved")
        };
    }
    dialog(what)
}

#[cfg(target_os = "macos")]
fn dialog(what: &str) -> Result<()> {
    let by = agent().unwrap_or_else(|| "A program".into());
    let text = format!("{by} wants to change your Presto vault.\n\n{what}");
    let script = "on run argv\n\
        display dialog (item 1 of argv) with title \"Presto\" buttons {\"Deny\", \"Allow\"} default button \"Deny\" cancel button \"Deny\" with icon caution giving up after 120\n\
        if gave up of result then error number -128\n\
        end run";
    let status = std::process::Command::new("/usr/bin/osascript")
        .arg("-e")
        .arg(script)
        .arg(&text)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()?;
    if status.success() {
        Ok(())
    } else {
        bail!("not approved")
    }
}

#[cfg(not(target_os = "macos"))]
fn dialog(_what: &str) -> Result<()> {
    bail!("this needs approval from a person at a terminal")
}

pub fn person(home: &Home, vault_doc: &presto_core::Doc, why: &str) -> Result<()> {
    if agent().is_some() {
        bail!("{why} is for a person only; agents never get secret values");
    }
    if let Some(yes) = test_answer(home) {
        return if yes { Ok(()) } else { bail!("not approved") };
    }
    if tty().is_none() {
        bail!("{why} needs a person at a terminal");
    }
    let sk = home.secret_key(vault_doc.vault_id())?.ok_or_else(|| {
        anyhow::anyhow!("this device has no secret key for the vault; run `presto join`")
    })?;
    let pw = password(home, &format!("{why}: vault password: "))?;
    presto_core::Vault::unlock(vault_doc.clone(), &pw, &sk, &home.device.device_id)?;
    Ok(())
}
