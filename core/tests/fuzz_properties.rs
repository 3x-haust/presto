// Set PRESTO_FUZZ_SEED and PRESTO_FUZZ_CASES to replay or extend a run.
use presto_core::crypto;
use presto_core::io::{ExportOptions, export_csv, export_json, import_csv, import_json};
use presto_core::{Item, ItemType, Vault};
use rand::rngs::SmallRng;
use rand::{Rng, RngExt, SeedableRng};

fn cases() -> impl Iterator<Item = (u64, SmallRng)> {
    let setting = |name, default| {
        std::env::var(name).map_or(default, |value| value.parse::<u64>().expect(name))
    };
    let first = setting("PRESTO_FUZZ_SEED", 0);
    let count = setting("PRESTO_FUZZ_CASES", 64);
    assert!(count > 0, "PRESTO_FUZZ_CASES must be positive");
    (0..count).map(move |i| {
        let seed = first.wrapping_add(i);
        (seed, SmallRng::seed_from_u64(seed))
    })
}

fn text(rng: &mut SmallRng) -> String {
    let alphabet = [
        'a', '0', ' ', ',', '"', '\n', '\r', '\t', '한', '🗝', '\u{301}',
    ];
    (0..rng.random_range(0..64))
        .map(|_| alphabet[rng.random_range(0..alphabet.len())])
        .collect()
}

#[test]
fn authenticated_encryption_round_trip() {
    for (seed, mut rng) in cases() {
        let mut plain = vec![0; rng.random_range(0..=1024)];
        rng.fill_bytes(&mut plain);
        let key = rng.random();
        let nonce = rng.random();
        let ad = text(&mut rng);
        let sealed = crypto::seal_with_nonce(&key, &nonce, &plain, &ad);
        assert_eq!(
            crypto::open(&key, &sealed, &ad).unwrap().as_slice(),
            plain,
            "seed {seed}"
        );
        assert!(
            crypto::open(&key, &sealed, &(ad.clone() + "!")).is_err(),
            "seed {seed}"
        );

        let mut bytes = crypto::unb64(&sealed).unwrap();
        let pos = rng.random_range(0..bytes.len());
        bytes[pos] ^= 1 << rng.random_range(0..8);
        assert!(
            crypto::open(&key, &crypto::b64(&bytes), &ad).is_err(),
            "seed {seed}"
        );
    }
}

#[test]
fn native_exports_preserve_login_text() {
    for (seed, mut rng) in cases() {
        let mut item = Item::new(ItemType::Login, format!(" title {} ", text(&mut rng)));
        item.folder = Some(format!(" folder {} ", text(&mut rng)));
        item.urls
            .push(format!("https://example.org/records?a={},{}", seed, seed));
        item.set("username", format!("u{}", text(&mut rng)));
        item.set("password", format!("p{}", text(&mut rng)));
        item.notes = text(&mut rng);
        let items = [item];
        let opts = ExportOptions::default();
        let csv = export_csv(&items, opts);
        assert_eq!(import_csv(&csv, 0).unwrap().items, items, "CSV seed {seed}");
        let json = export_json(&items, opts);
        assert_eq!(import_json(&json).unwrap().items, items, "JSON seed {seed}");
    }
}

#[test]
fn concurrent_updates_and_deletes_converge() {
    let mut base = Vault::create("test passphrase", "base", 0).unwrap().vault;
    let id = base.add(Item::new(ItemType::Note, "original"), 1).unwrap();
    let fork = |device| Vault::with_key(base.doc().clone(), base.key().clone(), device).unwrap();

    for (seed, mut rng) in cases() {
        let mut a = fork("a");
        let same_device = rng.random();
        let mut b = fork(if same_device { "a" } else { "b" });
        for peer in [&mut a, &mut b] {
            for _ in 0..rng.random_range(1..=4) {
                let mut item = peer.get(&id).unwrap();
                item.notes = text(&mut rng);
                peer.update(&id, item, rng.random_range(0..=5)).unwrap();
            }
            if rng.random() {
                peer.delete(&id, rng.random_range(0..=5)).unwrap();
            }
        }

        let left = a.doc().clone();
        let right = b.doc().clone();
        let left_entry = &left.items[&id];
        let right_entry = &right.items[&id];
        let priority =
            |entry: &presto_core::vault::Entry| (entry.at, entry.by == "b", entry.deleted);
        let order = priority(left_entry).cmp(&priority(right_entry));
        for (peer, remote) in [(&mut a, &right), (&mut b, &left)] {
            peer.merge(remote).unwrap();
            let result = &peer.doc().items[&id];
            assert!(
                result == left_entry || result == right_entry,
                "merge seed {seed}"
            );
            if order.is_gt() {
                assert_eq!(result, left_entry, "priority seed {seed}");
            } else if order.is_lt() {
                assert_eq!(result, right_entry, "priority seed {seed}");
            }
            let after = peer.doc().clone();
            assert!(!peer.merge(remote).unwrap().changed(), "replay seed {seed}");
            assert_eq!(peer.doc(), &after, "replay seed {seed}");
        }
        assert_eq!(a.doc(), b.doc(), "convergence seed {seed}");
    }
}

#[test]
fn three_devices_keep_offline_changes_after_reopening() {
    use presto_core::Doc;
    use rand::seq::SliceRandom;

    let mut base = Vault::create("test passphrase", "base", 0).unwrap().vault;
    let shared = base.add(Item::new(ItemType::Note, "shared"), 1).unwrap();
    let devices = ["a", "b", "c"];
    for (seed, mut rng) in cases() {
        let mut peers = devices
            .map(|name| Vault::with_key(base.doc().clone(), base.key().clone(), name).unwrap());
        let mut added = Vec::new();
        for peer in &mut peers {
            let title = format!("offline {}", peer.device());
            let id = peer.add(Item::new(ItemType::Note, &title), 2).unwrap();
            added.push((id, title));
            let at = rng.random_range(2..=4);
            if rng.random() {
                peer.delete(&shared, at).unwrap();
            } else {
                let mut item = peer.get(&shared).unwrap();
                item.notes = text(&mut rng);
                peer.update(&shared, item, at).unwrap();
            }
        }
        let snapshots = peers.each_ref().map(|peer| peer.doc().clone());
        let winner = snapshots
            .iter()
            .map(|doc| &doc.items[&shared])
            .max_by_key(|e| (e.at, &e.by))
            .unwrap();
        for peer in &mut peers {
            let mut delivery = [0, 1, 2];
            delivery.shuffle(&mut rng);
            for index in delivery {
                peer.merge(&snapshots[index]).unwrap();
                let restored = Doc::from_json(&peer.doc().to_json()).unwrap();
                *peer = Vault::with_key(restored, base.key().clone(), peer.device()).unwrap();
                peer.merge(base.doc()).unwrap();
            }
            assert_eq!(peer.doc().items.len(), 4, "seed {seed}");
            assert_eq!(&peer.doc().items[&shared], winner, "seed {seed}");
            for (id, title) in &added {
                assert_eq!(&peer.get(id).unwrap().title, title, "seed {seed}");
            }
        }
        assert_eq!(peers[0].doc(), peers[1].doc(), "seed {seed}");
        assert_eq!(peers[1].doc(), peers[2].doc(), "seed {seed}");
    }
}

#[test]
fn vendor_csv_accounts_for_each_login_and_preserves_multiline_notes() {
    use presto_core::io::without_duplicates;

    for (seed, mut rng) in cases() {
        let (source, header) = match rng.random_range(0..3) {
            0 => ("Chrome", ["name", "url", "username", "password", "note"]),
            1 => (
                "Bitwarden",
                [
                    "name",
                    "login_uri",
                    "login_username",
                    "login_password",
                    "notes",
                ],
            ),
            _ => (
                "1Password",
                ["Title", "URL", "Username", "Password", "Notes"],
            ),
        };
        let mut w = csv::Writer::from_writer(Vec::new());
        let mut columns = header.to_vec();
        if source == "1Password" {
            columns.extend(["OTPAuth", "Archived"]);
        }
        w.write_record(columns).unwrap();
        let mut row = vec![
            "Example".to_owned(),
            "https://example.com".into(),
            "user".into(),
            format!(" {} ", text(&mut rng)),
            format!("\n{}\n", text(&mut rng)),
        ];
        if source == "1Password" {
            row.extend([String::new(), String::new()]);
        }
        w.write_record(&row).unwrap();
        w.write_record(&row).unwrap();
        row[1] = "https://another.example.org".into();
        w.write_record(&row).unwrap();
        let csv = String::from_utf8(w.into_inner().unwrap()).unwrap();
        let parsed = import_csv(&csv, 7).unwrap();
        assert_eq!(parsed.source, source, "seed {seed}");
        let plan = without_duplicates(&[], parsed);
        assert_eq!(
            (plan.items.len(), plan.skipped.len()),
            (2, 1),
            "seed {seed}"
        );
        for item in &plan.items {
            assert_eq!(item.get("password"), Some(row[3].as_str()), "seed {seed}");
            assert_eq!(item.notes, row[4], "seed {seed}");
        }
        let replay = without_duplicates(&plan.items, import_csv(&csv, 8).unwrap());
        assert_eq!(
            (replay.items.len(), replay.skipped.len()),
            (0, 3),
            "seed {seed}"
        );
    }
}

#[test]
fn export_options_apply_to_csv_and_json() {
    for (seed, mut rng) in cases() {
        let mut login = Item::new(ItemType::Login, "example");
        login.set("username", "reader");
        login.set_password("old-password-marker", 1);
        login.set_password(format!("new-password-marker{}", text(&mut rng)), 2);
        login.set("custom", format!("private-field-marker{}", text(&mut rng)));
        login.secret.push("custom".into());
        login.notes = format!("notes-marker{}", text(&mut rng));
        login.totp = Some("totp-marker".into());
        let opts = ExportOptions {
            passwords: rng.random(),
            notes: rng.random(),
            totp: rng.random(),
        };
        let items = [login];
        let csv = export_csv(&items, opts);
        let json = export_json(&items, opts);
        for output in [&csv, &json] {
            assert_eq!(
                output.contains("private-field-marker"),
                opts.passwords,
                "seed {seed}"
            );
            assert_eq!(
                output.contains("new-password-marker"),
                opts.passwords,
                "seed {seed}"
            );
            assert_eq!(output.contains("notes-marker"), opts.notes, "seed {seed}");
            assert_eq!(output.contains("totp-marker"), opts.totp, "seed {seed}");
        }
        assert_eq!(
            json.contains("old-password-marker"),
            opts.passwords,
            "seed {seed}"
        );
        for parsed in [import_csv(&csv, 0).unwrap(), import_json(&json).unwrap()] {
            assert_eq!(parsed.items.len(), 1, "seed {seed}");
            let restored = &parsed.items[0];
            assert_eq!(restored.get("username"), Some("reader"), "seed {seed}");
            assert_eq!(
                restored.get("custom"),
                items[0].get("custom").filter(|_| opts.passwords),
                "seed {seed}"
            );
            assert_eq!(
                restored.get("password"),
                items[0].get("password").filter(|_| opts.passwords),
                "seed {seed}"
            );
        }
    }
}

#[test]
fn wrapped_phrases_and_shuffled_emergency_pieces_restore_the_same_key() {
    use presto_core::{RecoveryKey, shamir};
    use rand::seq::SliceRandom;

    for (seed, mut rng) in cases() {
        let mut entropy = vec![0; 16 + 4 * rng.random_range(0..5)];
        rng.fill_bytes(&mut entropy);
        let recovery = RecoveryKey::from_entropy(&entropy).unwrap();
        let width = rng.random_range(1..=recovery.words().len());
        let wrapped = recovery
            .words()
            .chunks(width)
            .map(|line| line.join(" "))
            .collect::<Vec<_>>()
            .join("\r\n");
        let recovered =
            RecoveryKey::parse(&wrapped).unwrap_or_else(|_| panic!("wrapped seed {seed}"));
        assert!(
            recovered.phrase() == recovery.phrase(),
            "wrapped seed {seed}"
        );
        let kit = recovery.file(None, "example-vault");
        assert!(
            RecoveryKey::parse(&kit).unwrap().phrase() == recovery.phrase(),
            "kit seed {seed}"
        );

        let count = rng.random_range(2..=16);
        let need = rng.random_range(2..=count);
        let mut pieces = shamir::split_recovery(&recovery, need, count).unwrap();
        pieces.shuffle(&mut rng);
        let strings: Vec<_> = pieces.iter().map(|p| p.encode()).collect();
        let selected: Vec<_> = strings.iter().map(|s| s.as_str()).collect();
        assert!(
            shamir::recovery_from(&selected[..usize::from(need - 1)]).is_err(),
            "threshold seed {seed}"
        );
        for n in [need, count] {
            let restored = shamir::recovery_from(&selected[..usize::from(n)]).unwrap();
            assert!(restored.phrase() == recovery.phrase(), "subset seed {seed}");
        }
    }
}

#[test]
fn encrypted_item_edits_survive_restart_for_each_kind() {
    use presto_core::{Access, Doc, vault::open_with_item_key};
    let base = Vault::create("test passphrase", "writer", 0).unwrap().vault;
    for (seed, mut rng) in cases() {
        let kind = ItemType::ALL[seed as usize % ItemType::ALL.len()];
        let mut writer = Vault::with_key(base.doc().clone(), base.key().clone(), "writer").unwrap();
        let mut item = Item::new(kind, format!("fixture!title!{seed}"));
        item.notes = format!("fixture!notes!{}", text(&mut rng));
        item.access = Some(Access::Never);
        item.set("custom", format!("fixture!value!{}", text(&mut rng)));
        item.secret.push("custom".into());
        let id = writer.add(item.clone(), 10).unwrap();
        let first_key = writer.item_key(&id).unwrap();
        item.created_at = 10;
        item.updated_at = 10;
        assert_eq!(writer.get(&id).unwrap(), item, "create seed {seed}");

        item.set("custom", format!("fixture!edited!{}", text(&mut rng)));
        writer.update(&id, item.clone(), 11).unwrap();
        item.updated_at = 11;
        let file = writer.doc().to_json();
        assert!(!file.contains("fixture!"), "plaintext seed {seed}");
        let reopened =
            Vault::with_key(Doc::from_json(&file).unwrap(), base.key().clone(), "reader").unwrap();
        assert_eq!(reopened.get(&id).unwrap(), item, "restart seed {seed}");
        assert!(
            open_with_item_key(reopened.doc(), &id, &first_key).is_err(),
            "old key seed {seed}"
        );
        let current_key = reopened.item_key(&id).unwrap();
        assert_eq!(
            open_with_item_key(reopened.doc(), &id, &current_key).unwrap(),
            item,
            "new key seed {seed}"
        );
    }
}
