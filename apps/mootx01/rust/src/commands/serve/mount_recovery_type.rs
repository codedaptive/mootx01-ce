//! commands/serve/mount_recovery_type.rs — `MountRecovery`, how a skipped mount's report tells the operator to clear it.
//! Named with `_type` because `mount_recovery.rs` holds the function of the same name.

/// How a skipped mount's report tells the operator to clear it. A hint names only a
/// command that clears the problem, so the ending depends on where the mount came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MountRecovery {
    /// The mount is a recorded mount this serve applies and no `--mount` argument
    /// names it: `db unmount <name>` takes it out of every later serve.
    Unmount,
    /// The mount is named only by a `--mount` argument: `db unmount` does not clear it,
    /// dropping the argument does.
    RemoveArgument,
    /// The mount is both recorded and named by a `--mount` argument: `db unmount` alone
    /// leaves the argument mounting it, and dropping the argument alone leaves the
    /// recorded mount, so the hint names both commands.
    UnmountAndRemoveArgument,
    /// No command follows. A pre-encryption orphan's guard sentence already names
    /// its one recovery, the
    /// rename, and unmounting does not open it. The guard for a set name with no
    /// catalog record (unreachable: `EstateCatalog::load` refuses a mounted list naming
    /// an unregistered estate) also uses it, as `db unmount` refuses an unregistered name.
    NoCommand,
}
