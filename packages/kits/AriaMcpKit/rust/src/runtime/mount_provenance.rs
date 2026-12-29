/// Where a mount came from, so a skipped mount's stderr line names it the way
/// the operator wrote it and says how to stop asking for it (S-216, S-223).
/// Twin of Swift `MountProvenance` (`Sources/AriaResident/EstateHost.swift`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MountProvenance {
    /// A mount recorded in the estate catalog under `name`; the operator
    /// removes it with `mootx01 db unmount <name>`. The name is shown as
    /// recorded, unredacted.
    Recorded { name: String },
    /// A mount given on the command line as `--mount <argument>`; the operator
    /// removes it from the command. The argument can be a connection string,
    /// so a skip line names it as `#{position} {masked}`, the argument through
    /// `redact_connection_password` (`command_line_mount_text`).
    ///
    /// `position` is the 1-based index of this `--mount` among the command line's
    /// `--mount` arguments, supplied by the host; the kit does not validate it. It
    /// tells two arguments apart once masking has made them read alike.
    CommandLine { argument: String, position: usize },
    /// A mount recorded in the catalog's mount list under `name` and also named by
    /// `--mount <argument>` on this command line. The operator removes both: the
    /// skip line names the recorded `name`, unredacted, and its action carries
    /// `mootx01 db unmount <name>` and the argument as `#{position} {masked}`
    /// (`command_line_mount_text`).
    ///
    /// `position` is the 1-based index of this `--mount` among the command line's
    /// `--mount` arguments, supplied by the host; the kit does not validate it.
    RecordedAndCommandLine { name: String, argument: String, position: usize },
}
