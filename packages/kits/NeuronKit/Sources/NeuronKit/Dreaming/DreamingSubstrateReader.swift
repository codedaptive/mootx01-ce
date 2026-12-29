// DreamingSubstrateReader.swift
//
// The read seam of `DreamingDaemon` (DreamingDaemon.swift).

import Foundation
import GeniusLocusKit
import IntellectusLib
import SubstrateTypes

/// Read surface the dreaming daemon mines (tick steps 1–2 and 5;
/// NEURONKIT_SPEC § 12.2, § 12.3, § 12.5). Dependency seam; `EstateDreamingReader` is the
/// production adapter that binds each method to the corresponding GLK
/// estate read. All three reads are pure inputs — the daemon mutates
/// nothing through this protocol.
public protocol DreamingSubstrateReader: Sendable {

    /// Recall-trace rows in the recent reward window. The daemon derives
    /// reward from each via the `RewardSource` seam. `since`
    /// and `now` bound the window; the adapter filters by `recalledAt`.
    func recentRecallTraces(since: Date, now: Date) async throws -> [RecallTraceItem]

    /// Drained dreaming-queue windows for the estate (step 2). Each inner
    /// array is the set of drawer IDs from one `DreamingItem` — a single
    /// recall event that co-recalled ≥ 2 distinct drawers. The daemon
    /// enumerates all distinct pairs within each window and bumps
    /// `coRecallCounts` once per pair per window, so counts accumulate
    /// across drain events. The adapter delegates to
    /// `GeniusLocusKit.drainDreamingItems(for:)`, which drains the
    /// estate's dreaming queue and replies Done to consumed jobs.
    func drainDreamingWindow() async throws -> [[String]]

    /// Existing Tunnel nouns. REM-ALPHA reads the declared ones (not
    /// tombstoned, `isDreamed == false`, retired or not) to suppress candidates
    /// for a pair the substrate already declares (step 5). REM-THETA reads only
    /// the active declared ones (also not retired, lifecycle `.active`).
    func existingTunnels() async throws -> [Tunnel]

    /// All non-retired tunnels whose `isDreamed` bit is set.
    ///
    /// OMEGA calls this to enumerate the active dreamed-tunnel population.
    /// The retire predicate is: `isDreamed AND not reinforced by recall in the
    /// OMEGA window`. Declared tunnels (`isDreamed == false`) are never returned
    /// and are therefore never retired (§ 12.8 guard). REM-ALPHA and REM-THETA
    /// also read it for duplicate suppression; retired tunnels are excluded so a
    /// retired dreamed pair does not appear in both the retire sweep and the
    /// suppression set.
    func dreamedActiveTunnels() async throws -> [Tunnel]
}
