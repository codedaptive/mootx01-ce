// codechi:test zit
use crate::cached_entry_has_partition;

#[test]
fn an_entry_holds_a_partition_only_when_a_numbered_plan_carries_its_model() {
    let scratch = crate::test_setup::ScratchDir::new("has-partition");
    let rows: [(&str, &[&str], &[&str], bool); 5] = [
        ("compiled", &["0_static_mlprogram"], &["0_static_mlprogram/model"], true),
        ("no-partition", &[], &[], false),
        ("partition-without-model", &["1_static_mlprogram"], &[], false),
        ("empty-prefix", &["_static_mlprogram"], &["_static_mlprogram/model"], false),
        ("non-digit-prefix", &["a_static_mlprogram"], &["a_static_mlprogram/model"], false),
    ];
    for (name, dirs, files, expected) in rows {
        let entry = scratch.path().join(name);
        std::fs::create_dir_all(&entry).unwrap();
        for dir in dirs {
            std::fs::create_dir_all(entry.join(dir)).unwrap();
        }
        for file in files {
            std::fs::write(entry.join(file), b"plan").unwrap();
        }
        assert_eq!(cached_entry_has_partition(&entry), Ok(expected), "{name}");
    }
}

#[cfg(unix)]
#[test]
fn unreadable_plan_folders_fail_unless_another_partition_is_in_place() {
    use crate::test_setup::LockedFolders;
    use crate::OnnxRuntimeError;

    let scratch = crate::test_setup::ScratchDir::new("has-partition-unreadable");
    let make_entry = |name: &str, count: usize| {
        let entry = scratch.path().join(name);
        for index in 0..count {
            let partition = entry.join(format!("{index}_static_mlprogram"));
            std::fs::create_dir_all(&partition).unwrap();
            std::fs::write(partition.join("model"), b"plan").unwrap();
        }
        entry
    };

    for (name, mode) in [("unlistable", 0o100), ("unsearchable", 0o600)] {
        let entry = make_entry(name, 1);
        let partition = entry.join("0_static_mlprogram");
        let (folder, expected) = if mode == 0o100 {
            (&entry, entry.clone())
        } else {
            (&partition, partition.join("model"))
        };
        let mut locked = LockedFolders(Vec::new());
        locked.lock(folder, mode);
        let result = cached_entry_has_partition(&entry);
        drop(locked);
        match result {
            Err(OnnxRuntimeError::PlanFolderNotRead { path, .. }) => {
                assert_eq!(path, expected, "{name}");
            }
            other => panic!("{name}: expected PlanFolderNotRead, got {other:?}"),
        }
    }

    let entry = make_entry("in-place", 4);
    let partitions: Vec<_> = std::fs::read_dir(&entry)
        .unwrap()
        .map(|item| item.unwrap().path())
        .collect();
    let mut locked = LockedFolders(Vec::new());
    for partition in &partitions[..partitions.len() - 1] {
        locked.lock(partition, 0o600);
    }
    let result = cached_entry_has_partition(&entry);
    drop(locked);
    assert_eq!(result, Ok(true), "in-place");
}
