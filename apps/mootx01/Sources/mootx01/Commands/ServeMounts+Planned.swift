// ServeMounts+Planned.swift
//
// ServeMounts.Planned: one mount of the set, with where it came from.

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
    /// One mount of the set, with where it came from, which decides the hint on its skip line
    /// (`skippedLine`).
    struct Planned: Sendable {
        /// The mounted estate's catalog record.
        let record: EstateRecord
        /// The mount is one of the recorded mounts this serve applies: the install catalog's
        /// mounted list (without the active estate) when the serve is on the active estate on
        /// disk, the same rule `names` applies. A `--mount` argument that names a recorded
        /// mount does not change this. False for a mount named only by a `--mount` argument.
        let recorded: Bool
        /// A `--mount` argument names the mount, whether or not it is also recorded.
        let flagged: Bool
    }
}

#endif
