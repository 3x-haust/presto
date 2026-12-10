use presto_desktop::app::{AppCore, Draft, DraftField, Fail, GenOptions};
use serde_json::Value;

fn code(r: anyhow::Result<Value>) -> &'static str {
    Fail::from(r.expect_err("expected a failure")).code
}

#[test]
fn desktop_flow_with_a_throwaway_home() {
    let dir = std::env::temp_dir().join(format!("presto-desktop-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    unsafe {
        std::env::set_var("PRESTO_HOME", &dir);
        std::env::set_var("PRESTO_INSECURE_TEST_STORE", "1");
    }
    let core = AppCore::new();

    let s = core.status().unwrap();
    assert_eq!(s["exists"], false);
    assert_eq!(s["biometric"]["available"], false);

    assert_eq!(
        code(core.setup_create("short".into(), "short".into())),
        "short"
    );
    assert_eq!(
        code(core.setup_create("long enough".into(), "different!".into())),
        "mismatch"
    );
    let made = core
        .setup_create("correct horse".into(), "correct horse".into())
        .unwrap();
    let words: Vec<String> = made["words"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| w.as_str().unwrap().to_owned())
        .collect();
    assert_eq!(words.len(), 12);
    assert!(made["secretKey"].as_str().unwrap().starts_with("P1-"));
    let kit = dir.join("kit.txt");
    core.setup_save_kit(kit.to_string_lossy().into()).unwrap();
    assert!(std::fs::read_to_string(&kit).unwrap().contains(&words[0]));
    core.setup_finish().unwrap();
    assert_eq!(core.status().unwrap()["locked"], false);

    let draft = Draft {
        kind: "login".into(),
        title: "GitHub".into(),
        sites: vec!["https://github.com".into()],
        fields: vec![
            DraftField {
                label: "username".into(),
                value: "mina".into(),
                secret: false,
            },
            DraftField {
                label: "password".into(),
                value: "first-pass-123".into(),
                secret: true,
            },
        ],
        totp: Some("JBSWY3DPEHPK3PXP".into()),
        tags: vec!["work".into()],
        ..Default::default()
    };
    let id = core.item_save(None, draft).unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let list = core.items_list().unwrap();
    assert_eq!(list["items"].as_array().unwrap().len(), 1);
    assert_eq!(list["items"][0]["subtitle"], "mina");
    assert_eq!(list["items"][0]["access"], "unlocked");

    let open = core.item_open(id.clone()).unwrap();
    let pw = open["fields"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["label"] == "password")
        .unwrap();
    assert!(
        pw.get("value").is_none(),
        "secret values stay out of the overview"
    );
    assert_eq!(
        core.item_reveal(id.clone(), "password".into()).unwrap()["value"],
        "first-pass-123"
    );
    core.item_copy(id.clone(), "password".into()).unwrap();
    assert_eq!(core.test_clipboard().as_deref(), Some("first-pass-123"));
    assert_eq!(
        core.item_totp(id.clone()).unwrap()["code"]
            .as_str()
            .unwrap()
            .len(),
        6
    );

    let mut edit: Draft = serde_json::from_value(core.item_draft(id.clone()).unwrap()).unwrap();
    edit.fields[1].value = "second-pass-456".into();
    core.item_save(Some(id.clone()), edit).unwrap();
    let open = core.item_open(id.clone()).unwrap();
    assert_eq!(open["history"].as_array().unwrap().len(), 1);
    assert_eq!(
        core.item_reveal(id.clone(), "history:0".into()).unwrap()["value"],
        "first-pass-123"
    );

    let card = core.item_new_draft("card".into()).unwrap();
    let mut card: Draft = serde_json::from_value(card).unwrap();
    card.title = "Visa".into();
    card.fields[1].value = "4111 1111 1111 4242".into();
    let card_id = core.item_save(None, card).unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let list = core.items_list().unwrap();
    let c = list["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["id"] == card_id.as_str())
        .unwrap();
    assert_eq!(c["subtitle"], "•••• 4242");
    assert_eq!(c["access"], "never");
    assert!(!core.agent_allowed(&card_id));
    assert!(core.agent_allowed(&id));
    core.set_agent_default("never".into()).unwrap();
    assert!(!core.agent_allowed(&id));
    core.set_agent_default("unlocked".into()).unwrap();

    let g = core.generate(GenOptions::default()).unwrap();
    assert_eq!(g["value"].as_str().unwrap().chars().count(), 20);
    let p = core
        .generate(GenOptions {
            mode: "passphrase".into(),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(p["value"].as_str().unwrap().split('-').count(), 4);

    let csv = dir.join("import.csv");
    std::fs::write(&csv, "name,url,username,password\nGitHub,https://github.com,mina,x\nSlack,https://slack.com,mina,slack-pass-1\n").unwrap();
    let preview = core.import_preview(csv.to_string_lossy().into()).unwrap();
    assert_eq!(preview["items"].as_array().unwrap().len(), 1);
    assert_eq!(preview["skipped"].as_array().unwrap().len(), 1);
    assert_eq!(preview["skipped"][0]["row"], 2);
    assert_eq!(
        core.import_commit(csv.to_string_lossy().into()).unwrap()["imported"],
        1
    );

    let out = dir.join("export.json");
    assert_eq!(
        code(core.export(
            out.to_string_lossy().into(),
            "json".into(),
            true,
            true,
            true,
            "nope nope".into()
        )),
        "wrong-password"
    );
    core.export(
        out.to_string_lossy().into(),
        "json".into(),
        false,
        true,
        true,
        "correct horse".into(),
    )
    .unwrap();
    assert!(
        !std::fs::read_to_string(&out)
            .unwrap()
            .contains("second-pass-456")
    );

    let check = core.check().unwrap();
    assert_eq!(check["checked"], 3);

    let key = core.share_key().unwrap();
    assert!(key["key"].as_str().unwrap().starts_with("PP1-"));
    let share = dir.join("item.prestoshare");
    core.share_item(
        id.clone(),
        key["key"].as_str().unwrap().into(),
        "Mina".into(),
        "correct horse".into(),
        share.to_string_lossy().into(),
    )
    .unwrap();
    let got = core
        .receive_preview(share.to_string_lossy().into())
        .unwrap();
    assert_eq!(got["title"], "GitHub");
    assert_eq!(got["check"], key["check"]);

    let sync = dir.join("cloud");
    core.sync_set(sync.to_string_lossy().into()).unwrap();
    assert!(sync.join("Presto").exists());
    core.sync_off().unwrap();

    core.change_password(
        "correct horse".into(),
        "battery staple".into(),
        "battery staple".into(),
    )
    .unwrap();
    core.lock().unwrap();
    assert_eq!(code(core.items_list()), "locked");
    assert_eq!(code(core.unlock("correct horse".into())), "wrong-password");
    core.unlock("battery staple".into()).unwrap();

    core.item_set_access(id.clone(), Some("always".into()))
        .unwrap();
    assert_eq!(
        code(core.set_always_while_locked(true, Some("nope nope".into()))),
        "wrong-password"
    );
    let s = core
        .set_always_while_locked(true, Some("battery staple".into()))
        .unwrap();
    assert_eq!(s["alwaysWhileLocked"], true);
    core.lock().unwrap();
    assert!(
        core.agent_allowed(&id),
        "always items stay usable while locked"
    );
    core.unlock("battery staple".into()).unwrap();
    core.set_always_while_locked(false, None).unwrap();
    core.lock().unwrap();
    assert!(!core.agent_allowed(&id));
    core.unlock("battery staple".into()).unwrap();

    let started = core.recovery_new_start("battery staple".into()).unwrap();
    let new_words: Vec<String> = started["words"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| w.as_str().unwrap().to_owned())
        .collect();
    let picks: Vec<usize> = started["picks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p.as_u64().unwrap() as usize)
        .collect();
    assert_eq!(
        code(core.recovery_new_confirm(vec!["a".into(), "b".into(), "c".into()])),
        "words"
    );
    core.recovery_new_confirm(picks.iter().map(|i| new_words[*i].clone()).collect())
        .unwrap();
    assert_eq!(code(core.recovery_check(words.join(" "))), "wrong-recovery");
    core.recovery_check(new_words.join(" ")).unwrap();

    let pieces_dir = dir.join("pieces");
    let kit = core
        .emergency_kit(
            new_words.join(" "),
            3,
            2,
            pieces_dir.to_string_lossy().into(),
        )
        .unwrap();
    let paths = kit["paths"].as_array().unwrap();
    assert_eq!(paths.len(), 3);
    let p1 = core
        .recovery_from_file(paths[0].as_str().unwrap().into())
        .unwrap()["piece"]
        .as_str()
        .unwrap()
        .to_owned();
    let p3 = core
        .recovery_from_file(paths[2].as_str().unwrap().into())
        .unwrap()["piece"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(code(core.recovery_check(p1.clone())), "pieces");

    core.lock().unwrap();
    core.recover_finish(
        format!("{p1}\n{p3}"),
        "from pieces 1".into(),
        "from pieces 1".into(),
    )
    .unwrap();
    assert_eq!(core.status().unwrap()["locked"], false);

    core.item_delete(card_id).unwrap();
    let acts = core.activity(Some(id.clone())).unwrap();
    assert!(
        acts.as_array()
            .unwrap()
            .iter()
            .any(|a| a["action"] == "copy")
    );

    assert_eq!(code(core.reset("nope".into())), "confirm");
    core.reset("reset".into()).unwrap();
    assert_eq!(core.status().unwrap()["exists"], false);

    let _ = std::fs::remove_dir_all(&dir);
}
