use presto_core::Vault;
use presto_local::{Device, Home, store::Store, write_private};
use std::sync::Barrier;

fn test_home(dir: &std::path::Path, device_id: &str) -> Home {
    std::fs::create_dir_all(dir).unwrap();
    Home {
        dir: dir.into(),
        device: Device {
            device_id: device_id.into(),
            vault: None,
            auto_lock_minutes: 10,
            sync: None,
            always_while_locked: false,
        },
        store: Store::TestFiles(dir.into()),
        vault_override: Some(dir.join("vault.presto")),
    }
}

#[test]
fn simultaneous_private_saves_publish_complete_files() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("device.presto");
    let count = 8;
    let start = Barrier::new(count);
    std::thread::scope(|scope| {
        for index in 1..=count {
            let path = &path;
            let start = &start;
            scope.spawn(move || {
                let data = vec![index as u8; 16 * 1024 * index];
                start.wait();
                write_private(path, &data).unwrap();
            });
        }
    });
    let data = std::fs::read(&path).unwrap();
    let value = data[0];
    assert!((1..=count).contains(&(value as usize)));
    assert_eq!(data, vec![value; 16 * 1024 * value as usize]);
    assert_eq!(dir.path().read_dir().unwrap().count(), 1);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(path.metadata().unwrap().permissions().mode() & 0o777, 0o600);
    }
}

#[test]
fn concurrent_creation_keeps_the_first_vault() {
    let dir = tempfile::tempdir().unwrap();
    let home = test_home(dir.path(), "test");
    let a = Vault::create("test passphrase a", "a", 0).unwrap().vault;
    let b = Vault::create("test passphrase b", "b", 0).unwrap().vault;
    let start = Barrier::new(2);
    let write = |vault: &Vault| {
        start.wait();
        home.write_new(vault).is_ok()
    };
    let results = std::thread::scope(|scope| {
        let first = scope.spawn(|| write(&a));
        let second = write(&b);
        (first.join().unwrap(), second)
    });
    assert_ne!(results.0, results.1);
    let winner = if results.0 { a } else { b };
    assert_eq!(&home.read_doc().unwrap(), winner.doc());
}

#[test]
fn failed_publication_cleans_up_its_temporary_file() {
    let dir = tempfile::tempdir().unwrap();
    let destination = dir.path().join("snapshots");
    std::fs::create_dir(&destination).unwrap();
    assert!(write_private(&destination, b"test").is_err());
    assert_eq!(dir.path().read_dir().unwrap().count(), 1);
    assert!(destination.is_dir());
}

#[test]
fn reconnecting_three_offline_devices_survives_restart_and_repeated_sync() {
    use presto_core::{Item, ItemType};

    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("cloud");
    let mut homes = ["a", "b", "c"].map(|id| test_home(&root.path().join(id), id));
    let mut base = Vault::create("test passphrase", "origin", 0).unwrap().vault;
    let shared = base.add(Item::new(ItemType::Note, "shared"), 1).unwrap();
    let mut private_ids = Vec::new();
    for home in &homes {
        let device = &home.device.device_id;
        let mut peer = Vault::with_key(base.doc().clone(), base.key().clone(), device).unwrap();
        private_ids.push(peer.add(Item::new(ItemType::Note, device), 2).unwrap());
        if device == "c" {
            peer.delete(&shared, 3).unwrap();
        } else {
            let mut edit = peer.get(&shared).unwrap();
            edit.notes = device.clone();
            peer.update(&shared, edit, 3).unwrap();
        }
        home.write_new(&peer).unwrap();
    }

    let reopen = |home: &Home| {
        Vault::with_key(
            home.read_doc().unwrap(),
            base.key().clone(),
            &home.device.device_id,
        )
        .unwrap()
    };
    for home in &mut homes {
        home.device.sync = Some(folder.clone());
    }
    for index in [2, 0, 1, 1, 0, 2] {
        let home = &homes[index];
        let mut peer = reopen(home);
        let report = home.sync_now(&mut peer).unwrap().unwrap();
        assert!(report.unreadable.is_empty());
    }
    for home in &homes {
        let mut peer = reopen(home);
        assert!(peer.doc().items[&shared].deleted);
        assert_eq!(peer.doc().live_ids().count(), private_ids.len());
        for (id, source) in private_ids.iter().zip(&homes) {
            assert_eq!(peer.get(id).unwrap().title, source.device.device_id);
        }
        let replay = home.sync_now(&mut peer).unwrap().unwrap();
        assert!(!replay.wrote);
        assert!(!replay.merged.changed());
    }
}

#[test]
fn simultaneous_sync_saves_all_edits_locally_and_in_the_device_copy() {
    use presto_core::{Doc, Item, ItemType, sync};
    let root = tempfile::tempdir().unwrap();
    let mut home = test_home(&root.path().join("desktop"), "desktop");
    let cloud = root.path().join("cloud");
    home.device.sync = Some(cloud.clone());
    let base = Vault::create("test passphrase", "desktop", 0)
        .unwrap()
        .vault;
    home.write_new(&base).unwrap();
    let start = Barrier::new(4);
    std::thread::scope(|scope| {
        for i in 0..4 {
            let mut writer =
                Vault::with_key(base.doc().clone(), base.key().clone(), "desktop").unwrap();
            writer
                .add(Item::new(ItemType::Note, format!("note {i}")), 1)
                .unwrap();
            let start = &start;
            let home = &home;
            scope.spawn(move || {
                start.wait();
                home.sync_now(&mut writer).unwrap();
            });
        }
    });
    let local = home.read_doc().unwrap();
    let cloud_file = sync::device_file(&cloud, local.vault_id(), "desktop");
    let remote = Doc::from_json(&std::fs::read_to_string(cloud_file).unwrap()).unwrap();
    assert_eq!(local.live_ids().count(), 4);
    assert_eq!(remote, local);
}
