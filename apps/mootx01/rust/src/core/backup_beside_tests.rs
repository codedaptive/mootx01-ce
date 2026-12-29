// codechi:test rit
use std::os::unix::fs::PermissionsExt;

use super::*;
use crate::test_support::BackupBesideSetup;

#[test]
fn backup_beside_rows() {
    let rows: [(&str, BackupBesideSetup, u64, Option<&str>, &str, &str); 7] = [
        ("absent", BackupBesideSetup::Absent, 1_700_000_000, None, "", ""),
        ("fresh file", BackupBesideSetup::File, 1_700_000_000, Some("config.toml.bak-20231114-221320"), "", "new"),
        ("epoch", BackupBesideSetup::File, 0, Some("config.toml.bak-19700101-000000"), "", "new"),
        ("existing copy kept", BackupBesideSetup::ExistingCopy, 1_700_000_000, Some("config.toml.bak-20231114-221320"), "", "old"),
        ("existing directory kept", BackupBesideSetup::ExistingDirectoryCopy, 1_700_000_000, Some("config.toml.bak-20231114-221320"), "inside.txt", "old"),
        ("directory", BackupBesideSetup::Directory, 1_700_000_000, Some("config.toml.bak-20231114-221320"), "nested/leaf.txt", "leaf"),
        ("copy fails", BackupBesideSetup::ReadOnlyParent, 1_700_000_000, None, "", ""),
    ];
    for (label, setup, secs, expected_name, probe, expected_bytes) in rows {
        let dir = tempfile::tempdir().unwrap();
        let path = setup.prepare(dir.path());
        let result = backup_beside(&path, "bak", secs);
        std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o755)).unwrap();
        if setup == BackupBesideSetup::ReadOnlyParent {
            assert!(result.is_err(), "row {label}: {result:?}");
            continue;
        }
        let backup = result.unwrap_or_else(|e| panic!("row {label}: {e}"));
        assert_eq!(backup, expected_name.map(|n| dir.path().join(n)), "row {label}");
        let Some(backup) = backup else { continue };
        let probed = if probe.is_empty() { backup.clone() } else { backup.join(probe) };
        assert_eq!(std::fs::read(probed).unwrap(), expected_bytes.as_bytes(), "row {label}");
        if setup == BackupBesideSetup::ExistingDirectoryCopy {
            assert_eq!(std::fs::read_dir(&backup).unwrap().count(), 1, "row {label}");
            assert_eq!(std::fs::read(&path).unwrap(), b"new", "row {label}");
        }
    }
}
