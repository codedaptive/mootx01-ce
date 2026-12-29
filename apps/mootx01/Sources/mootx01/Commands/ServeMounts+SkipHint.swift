// ServeMounts+SkipHint.swift
//
// ServeMounts.SkipHint: the recovery clause that ends a skip line.

#if os(macOS)
import Foundation
import ArgumentParser
import AriaMCP
import AriaResident
import GeniusLocusKit
import LocusKit
import MootEstateOpen
import MootInstallerCore
import MootProductIdentity
import PersistenceKit
import os

extension ServeMounts {
    /// The recovery clause that ends a skip line: the commands that clear the problem, or none
    /// when no command does.
    enum SkipHint: Equatable, Sendable {
        /// The clause names `mootx01 db unmount <name>`: the mount is one of the recorded
        /// mounts this serve applies (`Planned.recorded`) and no `--mount` argument names it,
        /// so `db unmount` taking it off the mounted list clears it.
        case unmount
        /// The clause names the `--mount <name>` argument to remove: the mount is named only by
        /// a `--mount` argument in this serve. Even if it is recorded, those recorded mounts
        /// are not applied here, so `db unmount` alone would leave the argument mounting it.
        case dropArgument
        /// The clause names both: the mount is a recorded mount this serve applies and a
        /// `--mount` argument names it too, so it stays in the set until it is off the mounted
        /// list and the argument is gone.
        case unmountAndDropArgument
        /// No clause: a recorded name the install catalog no longer registers. `db unmount`
        /// refuses an unregistered name, so no command named here would clear it.
        case none

        /// The hint for a mount that passed name resolution, from where it came from
        /// (`Planned.recorded`, `Planned.flagged`): `unmount` for a recorded mount no
        /// `--mount` argument names, `unmountAndDropArgument` for a recorded mount a `--mount`
        /// argument names too, and `dropArgument` for one that is not recorded. A mount that
        /// is not recorded is in the set only because a `--mount` argument names it.
        init(recorded: Bool, flagged: Bool) {
            if recorded {
                self = flagged ? .unmountAndDropArgument : .unmount
            } else {
                self = .dropArgument
            }
        }
    }
}

#endif
