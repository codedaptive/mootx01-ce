// codechi:test zit
//! commands/serve/tests/skipped_line.rs — the skipped-mount line's shape tests.

/// R-301 / S-216 R2: a skipped mount prints one non-fatal line, built in one
/// place, with one ending per recovery. A recorded-only mount ends with the
/// `db unmount` command; a mount named only by `--mount` ends by telling the
/// operator to drop that argument; a mount that is both names both commands; an
/// orphan's guard sentence is the whole tail.
#[test]
fn skipped_mount_line_has_the_one_non_fatal_shape() {
    use super::MountRecovery;
    assert_eq!(
        super::skipped_mount_line("lab", "no estate at /x/lab", MountRecovery::Unmount),
        "mootx01 serve: mount 'lab' skipped: no estate at /x/lab; run `mootx01 db unmount lab`."
    );
    assert_eq!(
        super::skipped_mount_line("lab", "no estate at /x/lab", MountRecovery::RemoveArgument),
        "mootx01 serve: mount 'lab' skipped: no estate at /x/lab; remove `--mount lab` from the command."
    );
    assert_eq!(
        super::skipped_mount_line("lab", "no estate at /x/lab", MountRecovery::UnmountAndRemoveArgument),
        "mootx01 serve: mount 'lab' skipped: no estate at /x/lab; run `mootx01 db unmount lab` and remove `--mount lab` from the command."
    );
    assert_eq!(
        super::skipped_mount_line("lab", "Rename it back, then start again.", MountRecovery::NoCommand),
        "mootx01 serve: mount 'lab' skipped: Rename it back, then start again."
    );
}

/// A skipped mount with no hint ends in one period, as the other endings do. A typed
/// message that already ends in a period (the orphan guard's sentence) gets none added.
#[test]
fn no_command_adds_only_a_missing_period() {
    use super::MountRecovery;
    assert_eq!(
        super::skipped_mount_line("ghost", "no estate named 'ghost' is registered", MountRecovery::NoCommand),
        "mootx01 serve: mount 'ghost' skipped: no estate named 'ghost' is registered."
    );
    assert_eq!(
        super::skipped_mount_line("ghost", "Rename it back, then start again.", MountRecovery::NoCommand),
        "mootx01 serve: mount 'ghost' skipped: Rename it back, then start again."
    );
}
