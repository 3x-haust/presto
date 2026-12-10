use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::Value;

struct Dev {
    home: PathBuf,
}

impl Dev {
    fn new(name: &str) -> Dev {
        let home = std::env::temp_dir().join(format!("presto-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        std::fs::create_dir_all(&home).unwrap();
        Dev { home }
    }

    fn cmd(&self, args: &[&str]) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_presto"));
        c.args(args)
            .env("PRESTO_HOME", &self.home)
            .env("PRESTO_INSECURE_TEST_STORE", "1")
            .env("PRESTO_TEST_PASSWORD", "correct horse battery")
            .env("PRESTO_TEST_APPROVE", "yes")
            .env_remove("CLAUDECODE")
            .env_remove("PRESTO_AGENT")
            .env_remove("PRESTO_VAULT")
            .stdin(Stdio::null());
        c
    }

    fn ok(&self, args: &[&str]) -> String {
        out_ok(self.cmd(args).output().unwrap(), args)
    }

    fn json(&self, args: &[&str]) -> Value {
        serde_json::from_str(&self.ok(args)).unwrap()
    }

    fn agent(&self, args: &[&str]) -> Output {
        self.cmd(args)
            .env("PRESTO_AGENT", "Claude")
            .output()
            .unwrap()
    }

    fn vault(&self) -> PathBuf {
        self.home.join("vault.presto")
    }
}

impl Drop for Dev {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.home);
    }
}

fn out_ok(o: Output, args: &[&str]) -> String {
    assert!(
        o.status.success(),
        "presto {args:?} failed: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    String::from_utf8(o.stdout).unwrap()
}

fn err(o: &Output) -> String {
    assert!(
        !o.status.success(),
        "expected failure, got {}",
        String::from_utf8_lossy(&o.stdout)
    );
    String::from_utf8_lossy(&o.stderr).into_owned()
}

fn read(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap()
}

#[test]
fn a_person_and_an_agent_share_a_vault() {
    let d = Dev::new("flow");
    let out = d.ok(&["init"]);
    assert!(out.contains("Your recovery key"));
    assert!(out.contains("P1-"));
    let file = read(&d.vault());
    assert!(!file.contains("Coupang"));

    let saved = d.json(&[
        "add",
        "login",
        "Coupang",
        "--url",
        "https://wing.coupang.com",
        "--set",
        "username=seller",
        "--generate",
    ]);
    let id = saved["saved"].as_str().unwrap().to_owned();
    let mut c = d.cmd(&[
        "add",
        "national_id",
        "주민등록증",
        "--stdin",
        "resident registration number",
    ]);
    c.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = c.spawn().unwrap();
    std::io::Write::write_all(&mut child.stdin.take().unwrap(), b"900101-1234567\n").unwrap();
    out_ok(child.wait_with_output().unwrap(), &["add national_id"]);

    let file = read(&d.vault());
    assert!(!file.contains("Coupang") && !file.contains("900101") && !file.contains("seller"));

    let list = d.agent(&["list", "--json"]);
    let list: Value = serde_json::from_slice(&list.stdout).unwrap();
    let items = list["items"].as_array().unwrap();
    assert_eq!(
        items.len(),
        1,
        "agents do not see items whose access is never"
    );
    assert_eq!(items[0]["title"], "Coupang");
    let text = serde_json::to_string(&items[0]).unwrap();
    assert!(text.contains("seller"));
    let pw_field = items[0]["fields"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["label"] == "password")
        .unwrap();
    assert!(pw_field.get("value").is_none());

    assert!(err(&d.agent(&["reveal", "Coupang"])).contains("agents never get secret values"));
    assert!(err(&d.agent(&["show", "주민등록증"])).contains("Never"));
    assert!(err(&d.agent(&["edit", "Coupang", "--access", "always"])).contains("only a person"));

    let revealed = d.ok(&["reveal", "Coupang", "password"]);
    assert_eq!(revealed.trim().chars().count(), 20);
    let human = d.json(&["list", "--json"]);
    assert_eq!(human["items"].as_array().unwrap().len(), 2);

    d.ok(&["edit", "Coupang", "--generate", "--why", "rotate"]);
    let again = d.ok(&["reveal", "Coupang", "password"]);
    assert_ne!(again, revealed);

    let acts = d.json(&["activity", "Coupang", "--json"]);
    assert!(
        acts.as_array()
            .unwrap()
            .iter()
            .any(|a| a["why"] == "rotate")
    );

    d.ok(&["lock"]);
    assert!(err(&d.agent(&["list"])).contains("locked"));
    d.ok(&["unlock", "--for", "15m"]);

    let csv = d.home.join("chrome.csv");
    std::fs::write(&csv, "name,url,username,password,note\nCoupang,https://www.coupang.com,seller,x,\nNaver,https://naver.com,me,Abc12345!,\n").unwrap();
    let plan = d.json(&["import", csv.to_str().unwrap(), "--dry-run", "--json"]);
    assert_eq!(plan["new"], 1);
    assert_eq!(plan["skipped"][0]["reason"], "already in the vault");
    let refused = d
        .cmd(&["import", csv.to_str().unwrap()])
        .env("PRESTO_TEST_APPROVE", "no")
        .output()
        .unwrap();
    assert!(err(&refused).contains("not approved"));
    d.ok(&["import", csv.to_str().unwrap()]);
    assert_eq!(
        d.json(&["list", "--json"])["items"]
            .as_array()
            .unwrap()
            .len(),
        3
    );

    let findings = d.json(&["check", "--json"]);
    assert!(
        findings["findings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f["problem"] == "weak")
    );

    let env_out = d.ok(&[
        "run",
        "--env",
        "PW=Coupang",
        "--",
        "sh",
        "-c",
        "test ${#PW} -eq 20 && echo ok",
    ]);
    assert_eq!(env_out.trim(), "ok");

    d.ok(&["rm", "Naver", "--why", "duplicate"]);
    assert_eq!(
        d.json(&["list", "--json"])["items"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        d.ok(&["show", &id]).lines().next().unwrap().trim(),
        "Coupang  (login)"
    );
}

#[test]
fn two_devices_sync_through_a_shared_file_and_recover() {
    let a = Dev::new("a");
    let kit = a.home.join("kit.txt");
    a.ok(&["init", "--kit", kit.to_str().unwrap()]);
    a.ok(&[
        "add",
        "login",
        "GitHub",
        "--url",
        "github.com",
        "--set",
        "username=me",
        "--generate",
    ]);
    let kit_text = read(&kit);
    let sk = kit_text
        .lines()
        .find_map(|l| l.strip_prefix("Secret key: "))
        .unwrap()
        .to_owned();
    let words = kit_text.lines().last().unwrap().to_owned();

    let shared = a.home.join("shared.presto");
    std::fs::copy(a.vault(), &shared).unwrap();

    let b = Dev::new("b");
    b.cmd(&["join", shared.to_str().unwrap()])
        .env("PRESTO_TEST_LINE", &sk)
        .output()
        .map(|o| out_ok(o, &["join"]))
        .unwrap();
    b.ok(&["add", "note", "from b", "--notes", "hello"]);
    assert_eq!(
        b.json(&["list", "--json"])["items"]
            .as_array()
            .unwrap()
            .len(),
        2
    );

    let report: Value = a.json(&["merge", shared.to_str().unwrap(), "--json"]);
    assert_eq!(report["added"], 1);
    assert_eq!(
        a.json(&["list", "--json"])["items"]
            .as_array()
            .unwrap()
            .len(),
        2
    );

    let wrong = b
        .cmd(&["unlock"])
        .env("PRESTO_TEST_PASSWORD", "not the password")
        .output()
        .unwrap();
    assert!(err(&wrong).contains("wrong password"));

    b.cmd(&["recover"])
        .env("PRESTO_TEST_LINE", &words)
        .env("PRESTO_TEST_NEW_PASSWORD", "brand new password")
        .output()
        .map(|o| out_ok(o, &["recover"]))
        .unwrap();
    b.ok(&["lock"]);
    b.cmd(&["unlock"])
        .env("PRESTO_TEST_PASSWORD", "brand new password")
        .output()
        .map(|o| out_ok(o, &["unlock new"]))
        .unwrap();

    let c = Dev::new("c");
    let bad = c
        .cmd(&["join", shared.to_str().unwrap()])
        .env("PRESTO_TEST_LINE", "P1-AAAA")
        .output()
        .unwrap();
    assert!(err(&bad).contains("secret key is invalid"));
}

#[test]
fn generate_prints_and_follows_rules() {
    let d = Dev::new("gen");
    let p = d.ok(&["generate", "--length", "32"]);
    assert_eq!(p.trim().chars().count(), 32);
    let w = d.ok(&["generate", "--words", "5"]);
    assert_eq!(w.trim().split('-').count(), 5);
}

#[test]
fn devices_sync_through_a_cloud_folder() {
    let a = Dev::new("sa");
    let kit = a.home.join("kit.txt");
    a.ok(&["init", "--kit", kit.to_str().unwrap()]);
    let sk = read(&kit)
        .lines()
        .find_map(|l| l.strip_prefix("Secret key: "))
        .unwrap()
        .to_owned();
    let cloud = a.home.join("cloud");
    a.ok(&["sync", "set", cloud.to_str().unwrap()]);
    a.ok(&[
        "add",
        "login",
        "Naver",
        "--url",
        "naver.com",
        "--set",
        "username=me",
        "--generate",
    ]);

    let b = Dev::new("sb");
    out_ok(
        b.cmd(&["join", cloud.to_str().unwrap()])
            .env("PRESTO_TEST_LINE", &sk)
            .output()
            .unwrap(),
        &["join cloud"],
    );
    assert_eq!(
        b.json(&["list", "--json"])["items"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    b.ok(&["add", "note", "from b", "--notes", "x"]);
    b.ok(&["rm", "Naver"]);

    let list = a.json(&["list", "--json"]);
    let titles: Vec<&str> = list["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["title"].as_str().unwrap())
        .collect();
    assert_eq!(titles, vec!["from b"]);

    let files: Vec<_> = std::fs::read_dir(cloud.join("Presto"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path()
        .read_dir()
        .unwrap()
        .collect();
    assert_eq!(
        files.len(),
        2,
        "one file per device, nobody overwrites another"
    );
    let report = a.json(&["sync", "--json"]);
    assert_eq!(report["devices"], 2);
}

#[test]
fn emergency_pieces_open_the_vault() {
    let d = Dev::new("em");
    let kit = d.home.join("kit.txt");
    d.ok(&["init", "--kit", kit.to_str().unwrap()]);
    let words = read(&kit).lines().last().unwrap().to_owned();
    let out = out_ok(
        d.cmd(&["emergency-kit", "--people", "3", "--need", "2"])
            .env("PRESTO_TEST_LINE", &words)
            .output()
            .unwrap(),
        &["kit"],
    );
    let files: Vec<&str> = out.lines().filter(|l| l.ends_with(".txt")).collect();
    assert_eq!(files.len(), 3);
    let piece = |f: &str| {
        read(Path::new(f))
            .lines()
            .find_map(|l| l.strip_prefix("Piece: "))
            .unwrap()
            .to_owned()
    };
    let p1 = piece(files[0]);
    let p3 = piece(files[2]);
    let agent = d
        .cmd(&["emergency-kit"])
        .env("PRESTO_AGENT", "x")
        .output()
        .unwrap();
    assert!(err(&agent).contains("person only"));
    out_ok(
        d.cmd(&["recover", "--pieces"])
            .env("PRESTO_TEST_LINES", format!("{p1}\n{p3}\n"))
            .env("PRESTO_TEST_NEW_PASSWORD", "after the pieces")
            .output()
            .unwrap(),
        &["recover --pieces"],
    );
    d.ok(&["lock"]);
    out_ok(
        d.cmd(&["unlock"])
            .env("PRESTO_TEST_PASSWORD", "after the pieces")
            .output()
            .unwrap(),
        &["unlock"],
    );
}

#[test]
fn share_an_item_with_another_vault() {
    let a = Dev::new("sha");
    let b = Dev::new("shb");
    a.ok(&["init"]);
    b.ok(&["init"]);
    a.ok(&[
        "add",
        "login",
        "Netflix",
        "--url",
        "https://netflix.com",
        "--set",
        "username=family",
        "--set",
        "password=movie-night-42",
    ]);
    let key = b.ok(&["share-key"]).trim().to_owned();
    assert!(key.starts_with("PP1-"));
    let file = a.home.join("netflix.prestoshare");
    let agent = a.agent(&[
        "share",
        "Netflix",
        "--to",
        &key,
        "--from",
        "Mom",
        "--out",
        file.to_str().unwrap(),
    ]);
    assert!(err(&agent).contains("person only"));
    a.ok(&[
        "share",
        "Netflix",
        "--to",
        &key,
        "--from",
        "Mom",
        "--out",
        file.to_str().unwrap(),
    ]);
    assert!(!read(&file).contains("movie-night"));
    let wrong = a
        .cmd(&["receive", file.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(err(&wrong).contains("not shared with this vault"));
    let got = b.json(&["receive", file.to_str().unwrap(), "--json"]);
    assert_eq!(got["from"], "Mom");
    let shown = b.json(&["show", "Netflix", "--json"]);
    assert!(shown.to_string().contains("shared"), "{shown}");
}

#[test]
fn leaked_passwords_are_found_without_sending_them() {
    let d = Dev::new("pwn");
    d.ok(&["init"]);
    d.ok(&[
        "add",
        "login",
        "Old forum",
        "--url",
        "https://forum.example.com",
        "--set",
        "password=password123",
    ]);
    d.ok(&[
        "add",
        "login",
        "Bank",
        "--url",
        "https://bank.example.com",
        "--set",
        "password=Zq8-unique-Tt4!kd0",
    ]);
    let ranges = d.home.join("ranges");
    std::fs::create_dir_all(&ranges).unwrap();
    std::fs::write(
        ranges.join("CBFDA"),
        "C6008F9CAB4083784CBD1874F76618D2A97:251682\r\n0018A45C4D1DEF81644B54AB7F969B88D65:0\r\n",
    )
    .unwrap();
    let out = d
        .cmd(&["check", "--breach", "--json"])
        .env("PRESTO_PWNED_DIR", &ranges)
        .output()
        .unwrap();
    let v: Value = serde_json::from_str(&out_ok(out, &["check"])).unwrap();
    let breached: Vec<&Value> = v["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| f["problem"] == "breached")
        .collect();
    assert_eq!(breached.len(), 1);
    assert_eq!(breached[0]["items"][0]["title"], "Old forum");
}

#[test]
fn always_items_work_while_locked_only_when_allowed() {
    let d = Dev::new("alw");
    d.ok(&["init"]);
    d.ok(&[
        "add",
        "api_credential",
        "Deploy token",
        "--set",
        "secret=tok-123",
        "--access",
        "always",
    ]);
    d.ok(&[
        "add",
        "api_credential",
        "Other token",
        "--set",
        "secret=tok-456",
    ]);
    let probe = |name: &str| {
        d.cmd(&[
            "run",
            "--env",
            &format!("T={name}"),
            "--",
            "sh",
            "-c",
            "printf %s \"$T\"",
        ])
        .env("PRESTO_AGENT", "Claude")
        .output()
        .unwrap()
    };
    d.ok(&["lock"]);
    assert!(err(&probe("Deploy token")).contains("locked"));
    d.ok(&["unlock"]);
    assert!(err(&d.agent(&["always-while-locked", "on"])).contains("person only"));
    d.ok(&["always-while-locked", "on"]);
    d.ok(&["lock"]);
    assert_eq!(out_ok(probe("Deploy token"), &["run"]), "tok-123");
    assert!(err(&probe("Other token")).contains("locked"));
    d.ok(&["unlock"]);
    d.ok(&["edit", "Deploy token", "--access", "unlocked"]);
    d.ok(&["lock"]);
    assert!(err(&probe("Deploy token")).contains("locked"));
    d.ok(&["unlock"]);
    d.ok(&["edit", "Deploy token", "--access", "always"]);
    d.ok(&["always-while-locked", "off"]);
    d.ok(&["lock"]);
    assert!(err(&probe("Deploy token")).contains("locked"));
}

#[test]
fn import_preview_and_commit_report_original_file_rows() {
    let d = Dev::new("import-source-rows");
    d.ok(&["init"]);
    let csv = d.home.join("records.csv");
    std::fs::write(&csv, "name,url,username,password,note\nA,https://example.com,a,x,\"first\nline\"\n,,,x,\nB,https://other.com,b,y,\nA,https://example.com,a,x,\n").unwrap();
    let path = csv.to_str().unwrap();
    let preview = d.json(&["import", path, "--dry-run", "--json"]);
    assert_eq!(preview["new"], 2);
    assert_eq!(preview["skipped"][0]["row"], 3);
    assert_eq!(preview["skipped"][1]["row"], 5);
    let commit = d.json(&["import", path, "--json"]);
    assert_eq!(preview, commit);
    let replay = d.json(&["import", path, "--dry-run", "--json"]);
    let rows: Vec<_> = replay["skipped"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["row"].as_u64().unwrap())
        .collect();
    assert_eq!(rows, [2, 3, 4, 5]);

    let json = d.home.join("records.json");
    let items = ["", "C", "C"].map(|name| {
        serde_json::json!({
            "type": "note", "title":name, "notes":"example", "createdAt":0, "updatedAt":0
        })
    });
    let export = serde_json::json!({"presto":1,"items":items});
    std::fs::write(&json, format!("\u{feff}  {export}")).unwrap();
    let path = json.to_str().unwrap();
    let preview = d.json(&["import", path, "--dry-run", "--json"]);
    assert_eq!(preview["new"], 1);
    assert_eq!(preview["skipped"][0]["row"], 1);
    assert_eq!(preview["skipped"][1]["row"], 3);
    assert_eq!(preview, d.json(&["import", path, "--json"]));
}
