// MountProvenance.swift
import Foundation

/// Where a mount came from, so a skipped mount's stderr line can name it the
/// way the operator wrote it and say how to stop asking for it (S-216, S-223).
public enum MountProvenance: Sendable, Equatable {
    /// A mount recorded in the estate catalog under `name`; the operator removes
    /// it with `mootx01 db unmount <name>`.
    case recorded(name: String)
    /// A mount given on the command line as `--mount <argument>`; the operator
    /// removes it from the command. The argument can be a connection string, so
    /// its password is redacted before any line names it. `position` is the
    /// 1-based index of this `--mount` among the command line's `--mount`
    /// arguments, supplied by the host and not validated by the kit; the line
    /// shows it as `#<position>` so two arguments that mask to the same text
    /// stay distinguishable.
    case commandLine(argument: String, position: Int)
    /// A mount recorded in the catalog's mount list under `name` and also named
    /// by `--mount <argument>` on this command line; the operator removes both,
    /// with `mootx01 db unmount <name>` and by dropping the flag. The line shows
    /// the recorded `name` as given, and redacts the argument's password.
    /// `position` is the 1-based index of this `--mount` among the command
    /// line's `--mount` arguments, supplied by the host and not validated by
    /// the kit.
    case recordedAndCommandLine(name: String, argument: String, position: Int)
}
