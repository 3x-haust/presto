use std::path::PathBuf;

use presto_core::{Item, ItemType, Vault};
use presto_local::{Home, now_ms, peers};

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("presto-peers-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn a_phone_pairs_with_a_computer_and_both_see_new_items() {
    unsafe {
        std::env::set_var("PRESTO_INSECURE_TEST_STORE", "1");
        std::env::set_var(
            "PRESTO_PEER_PORT",
            (40000 + std::process::id() % 20000).to_string(),
        );
    }
    if peers::local_ipv4().is_none() {
        eprintln!("no network: skipped");
        return;
    }
    let computer = Home::open_in(temp("computer"), None).unwrap();
    let phone = Home::open_in(temp("phone"), None).unwrap();

    let password = "correct horse battery staple";
    let mut created = Vault::create(password, &computer.device.device_id, now_ms()).unwrap();
    created
        .vault
        .add(Item::new(ItemType::Login, "From the computer"), now_ms())
        .unwrap();
    computer.write_new(&created.vault).unwrap();
    computer
        .keep_secret_key(created.vault.vault_id(), &created.secret_key)
        .unwrap();

    let server = peers::Server::new(computer.dir.clone(), std::sync::Arc::new(|_, _| {}));
    let offer = server.offer().unwrap();
    let code = peers::parse_code(offer["code"].as_str().unwrap()).unwrap();

    let wrong = peers::Code {
        token: zeroize::Zeroizing::new(vec![7u8; 32]),
        addrs: code.addrs.clone(),
        port: code.port,
        name: String::new(),
    };
    assert!(peers::pair(&wrong, &phone.device.device_id).is_err());

    let paired = peers::pair(&code, &phone.device.device_id).unwrap();
    assert!(
        peers::pair(&code, &phone.device.device_id).is_err(),
        "a code works once"
    );
    let sk = presto_core::SecretKey::parse(&paired.secret_key).unwrap();
    let mut on_phone =
        Vault::unlock(paired.doc.clone(), password, &sk, &phone.device.device_id).unwrap();
    phone.write_new(&on_phone).unwrap();
    phone.keep_secret_key(on_phone.vault_id(), &sk).unwrap();
    peers::keep(&phone, &paired).unwrap();
    assert_eq!(on_phone.items().len(), 1);

    on_phone
        .add(Item::new(ItemType::Login, "From the phone"), now_ms())
        .unwrap();
    phone.save(&mut on_phone).unwrap();

    created
        .vault
        .add(
            Item::new(ItemType::Login, "Later on the computer"),
            now_ms(),
        )
        .unwrap();
    computer.save(&mut created.vault).unwrap();

    let report = peers::sync_all(&phone, false).unwrap();
    assert_eq!(report.reached.len(), 1, "missed: {:?}", report.missed);

    presto_core::sync::pull(&mut on_phone, &peers::root(&phone.dir));
    assert_eq!(on_phone.items().len(), 3);

    presto_core::sync::pull(&mut created.vault, &peers::root(&computer.dir));
    assert_eq!(created.vault.items().len(), 3);

    assert_eq!(peers::list(&computer.dir).len(), 1);
    assert!(!peers::list(&computer.dir)[0].serves);
    assert!(peers::list(&phone.dir)[0].serves);
}

#[test]
#[ignore = "waits for a real phone: PRESTO_PAIR_WAIT=300 cargo test -p presto-local --test peers -- --ignored --nocapture"]
fn a_computer_waits_for_a_phone() {
    unsafe { std::env::set_var("PRESTO_INSECURE_TEST_STORE", "1") };
    let wait: u64 = std::env::var("PRESTO_PAIR_WAIT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(300);
    let computer = Home::open_in(temp("waiting-computer"), None).unwrap();
    let mut created = Vault::create(
        "correct horse battery staple",
        &computer.device.device_id,
        now_ms(),
    )
    .unwrap();
    created
        .vault
        .add(Item::new(ItemType::Login, "From the computer"), now_ms())
        .unwrap();
    computer.write_new(&created.vault).unwrap();
    computer
        .keep_secret_key(created.vault.vault_id(), &created.secret_key)
        .unwrap();
    let server = peers::Server::new(
        computer.dir.clone(),
        std::sync::Arc::new(|event, payload| println!("event {event} {payload}")),
    );
    let offer = server.offer().unwrap();
    println!("CODE {}", offer["code"].as_str().unwrap());
    println!("PASSWORD correct horse battery staple");
    let until = std::time::Instant::now() + std::time::Duration::from_secs(wait);
    while std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_secs(2));
        let r = presto_core::sync::pull(&mut created.vault, &peers::root(&computer.dir));
        if r.devices > 0 {
            println!("ITEMS {}", created.vault.items().len());
        }
    }
}
