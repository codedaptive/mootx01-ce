// SchemaDeclaration+Ladder.swift
//
// The shape of a schema declaration's migration ladder: holes, its end,
// the hops and columns a repair replays, and the hole refusal.

import Foundation

extension SchemaDeclaration {
    /// True when `stored` is a version this ladder cannot move: nonzero, no
    /// hop starts at it, and at least one hop starts below it. Such a
    /// version sits inside the ladder's range with no entry — a pre-release
    /// LocusKit estate at 11–18, for example. Replaying the hops above it
    /// and stamping the declared version would mark the estate current with
    /// every skipped hop's objects missing, so a runner must refuse instead.
    ///
    /// A stored version below every hop is not a hole: the base CREATE
    /// carried those versions and the ladder replays on top of it, which is
    /// how every kit whose ladder starts above 1 has always opened. A
    /// ladder with no hops never has a hole.
    public func ladderHasHole(atStoredVersion stored: Int) -> Bool {
        guard stored > 0, stored < version, !migrations.isEmpty else { return false }
        if migrations.contains(where: { $0.fromVersion == stored }) { return false }
        return migrations.contains(where: { $0.fromVersion < stored })
    }

    /// True when the ladder ends exactly at the declared version: it has no
    /// hops, or its highest `toVersion` equals `version` (PERSISTENCEKIT_SPEC
    /// I-7). A runner stamps the declared version once the ladder is done, so a
    /// ladder that stops below it would mark an estate current past operations
    /// that never ran, and one that overshoots names a version the declaration
    /// does not hold. No runner checks this at open; every kit's own test
    /// asserts it for each declaration it ships.
    public var ladderEndsAtDeclaredVersion: Bool {
        guard let end = migrations.map(\.toVersion).max() else { return true }
        return end == version
    }

    /// The refusal a runner throws for a hole, worded for the person who
    /// sees it: which kit, which version, and that a newer or older build
    /// is the only thing that moves it.
    public func ladderHoleError(atStoredVersion stored: Int) -> StorageError {
        .migrationFailed(
            version: stored,
            reason: "kit \(kitID) declares no migration from stored schema version \(stored); "
                + "opening would stamp version \(version) without the skipped objects. "
                + "This estate needs a build whose ladder starts at \(stored)."
        )
    }
}
