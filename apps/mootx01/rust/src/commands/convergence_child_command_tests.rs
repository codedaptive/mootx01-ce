// codechi:test rit
use super::convergence_child_command;

/// The child's arguments and hold marker: a held parent passes
/// `--no-restart` and the marker "1"; an unheld one removes the marker.
/// Every child carries the payload directory.
#[test]
fn convergence_child_command_carries_the_arguments_hold_marker_and_payload() {
    let payload = std::path::Path::new("/payload");
    let rows: [(Option<&str>, bool, bool, &[&str], Option<&str>); 4] = [
        (None, false, true, &["upgrade", "--converge-only", "--yes", "--no-restart"], Some("1")),
        (Some("work"), false, true, &["upgrade", "--converge-only", "--yes", "--db", "work", "--no-restart"], Some("1")),
        (None, true, false, &["upgrade", "--converge-only", "--yes", "--no-restart"], None),
        (None, false, false, &["upgrade", "--converge-only", "--yes"], None),
    ];
    for (db, no_restart, held, args, marker) in rows {
        let child = convergence_child_command(std::path::Path::new("/bin/mootx01"), db, no_restart, held, payload);
        assert_eq!(child.get_args().collect::<Vec<_>>(), args.iter().map(std::ffi::OsStr::new).collect::<Vec<_>>(), "{args:?}");
        let env = |key: &str| child.get_envs().find(|(k, _)| *k == std::ffi::OsStr::new(key)).map(|(_, v)| v);
        assert_eq!(env("MOOTX01_UPGRADE_AGENTS_HELD"), Some(marker.map(std::ffi::OsStr::new)), "{args:?} held {held}");
        assert_eq!(env(super::super::required_models::PAYLOAD_DIR_ENV), Some(Some(payload.as_os_str())), "{args:?}");
    }
}
