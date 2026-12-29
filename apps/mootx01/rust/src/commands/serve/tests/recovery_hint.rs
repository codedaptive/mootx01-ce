// codechi:test zit
//! commands/serve/tests/recovery_hint.rs — which recovery a skipped mount's hint names.

use super::support::recovery;

/// A skipped mount's recovery follows where the mount came from: a name only in the
/// catalog's recorded mount set is cleared by `db unmount`; a name only a `--mount`
/// argument gives is cleared by dropping the argument; a name that is both needs both.
#[test]
fn mount_recovery_follows_whether_the_name_is_recorded_given_by_argv_or_both() {
    use super::MountRecovery;
    let recorded = vec!["lab".to_owned(), "work".to_owned()];
    let argv = vec!["work".to_owned(), "scratch".to_owned()];
    assert_eq!(super::mount_recovery("lab", &recorded, &argv), MountRecovery::Unmount);
    assert_eq!(super::mount_recovery("work", &recorded, &argv), MountRecovery::UnmountAndRemoveArgument);
    assert_eq!(super::mount_recovery("scratch", &recorded, &argv), MountRecovery::RemoveArgument);
    assert_eq!(super::mount_recovery("lab", &[], &["lab".to_owned()]), MountRecovery::RemoveArgument);
    assert_eq!(super::mount_recovery("lab", &["lab".to_owned()], &[]), MountRecovery::Unmount);
}

/// "Recorded" for a skipped mount's hint means recorded AND applied by this serve
/// (§ 5.17). A serve that does not apply the recorded mounts (`--db` selecting
/// another estate or a transient path, `--in-memory`) has a mount in its set only because `--mount`
/// names it, so its one clearing command is removing that argument; `db unmount`
/// would leave it mounted. A serve on the active estate on disk applies them, so a
/// recorded mount there keeps the `db unmount` hint.
#[test]
fn a_recorded_mount_counts_for_the_hint_only_when_this_serve_applies_it() {
    use super::MountRecovery;
    assert_eq!(recovery("lab", false, false, &["lab"]), MountRecovery::RemoveArgument, "--db <other> --mount lab");
    assert_eq!(recovery("lab", true, true, &["lab"]), MountRecovery::RemoveArgument, "--in-memory --mount lab");
    assert_eq!(recovery("lab", true, false, &["lab"]), MountRecovery::UnmountAndRemoveArgument, "applied and given");
    assert_eq!(recovery("lab", true, false, &[]), MountRecovery::Unmount, "applied only");
}
