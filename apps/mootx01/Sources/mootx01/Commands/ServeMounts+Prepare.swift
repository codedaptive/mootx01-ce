// ServeMounts+Prepare.swift
//
// The per-mount at-rest posture resolve (preparePostures, prepare).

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
    /// Resolve each mount's at-rest posture, in set order, after the served estate's
    /// posture has resolved and before the served estate or any mount is opened. A mount
    /// whose posture does not resolve is skipped: it is reported (`reportSkipped`), it is left out
    /// of the result, and nothing is opened or written for it.
    ///
    /// - Parameter mounts: The mounts `plan` returned, in set order.
    /// - Returns: The mounts whose posture resolved, each with that posture, in the same order.
    static func preparePostures(_ mounts: [Planned]) -> [Prepared] {
        var prepared: [Prepared] = []
        for mount in mounts {
            do {
                prepared.append(try prepare(mount))
            } catch {
                reportSkipped(
                    name: mount.record.name, reason: postureReason(error: error),
                    hint: SkipHint(recorded: mount.recorded, flagged: mount.flagged),
                    privatePaths: privatePaths(of: mount.record))
            }
        }
        return prepared
    }

    /// Resolve one mount's at-rest posture and print its encryption-pending and posture notices, through
    /// the same step the served estate uses. Called by `preparePostures`.
    ///
    /// - Parameter mount: The mount, with its catalog record and where it came from.
    /// - Throws: The posture's own error; the caller names the estate it belongs to.
    static func prepare(_ mount: Planned) throws -> Prepared {
        let resolved = try ServeCommand.resolveAtRestPosture(for: mount.record)
        return Prepared(
            record: mount.record, recorded: mount.recorded, flagged: mount.flagged,
            encryption: resolved.encryption, declaration: resolved.declaration)
    }
}

#endif
