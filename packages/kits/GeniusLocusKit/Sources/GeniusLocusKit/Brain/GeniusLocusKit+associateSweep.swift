// GeniusLocusKit+associateSweep.swift
//
// The association-sweep verb and its shared proximity-scan core.
//
// One implementation, two triggers — the standing VectorSimilaritySignal
// (resident five-minute cadence) and the on-demand `associateSweep` verb
// (dream step 3.5, benchmark protocol v2). Pattern mirrors `huntContradictions`:
// one core, accessible to both the scheduler path and the verb path.
//
// ProximityScanCore (ProximityScanCore.swift) encapsulates the two-lane kNN scan (drawer-keyed lane
// under the caller's modelID, corpus lane under the corpus's own modelID),
// and within-pass symmetric pair dedup.
//
// associateSweep drives ProximityScanCore and then:
//   - loads all existing active associations upfront → settled set
//   - filters candidates against the settled set
//   - writes survivors directly through estate.associate(_:now:)
//   - returns AssociateSweepReport with probed/candidatePairs/written/deduplicated

import Foundation
import LocusKit
import SynapseKit
import CorpusKit

public extension GeniusLocusKit {

    /// Run one bounded vector-similarity association sweep outside the standing-signal scheduler.
    ///
    /// Shape mirrors the subject-sweep and huntContradictions patterns:
    /// one implementation, two triggers — the resident VectorSimilaritySignal
    /// cadence (via `proximityPass`) and this on-demand verb (dream step 3.5,
    /// benchmark protocol v2).
    ///
    /// Coverage argument:
    ///   - `probeLimit: nil` → ALL item IDs ("everything" coverage, for dream/benchmark use).
    ///   - `probeLimit: n` → the `n` most-recently-filed item IDs.
    ///
    /// Determinism invariant: this function has no stochastic steps. Probe
    /// order is `ORDER BY filed_at DESC, item_id ASC` from
    /// `VectorStore.recentItemIDs(limit:)` — a total order (no tied sort keys
    /// survive: filed_at ties break on item_id). `findNearest` returns
    /// `(distance ASC, vecHash ASC, itemID ASC)` — SYNAPSEKIT_SPEC's
    /// content-stable total order, so the k-cut keeps the SAME neighbours
    /// across independent provisionings of the same content. `settledSet` is
    /// checked, never iterated. Zero calls to shuffle/randomElement/arc4random
    /// in this file, in `ProximityScanCore.swift` or in the `VectorSimilaritySignal`
    /// files. Same-seed estate +
    /// same vector store → identical association output on repeated calls,
    /// subject to INSERT-OR-IGNORE in `addAssociation`.
    ///
    /// Dedup: all existing active (non-tombstoned) associations are loaded upfront
    /// into a settled set before the scan runs. Tombstoned associations are excluded
    /// from the settled set — a re-sweep can recreate a deleted association.
    ///
    /// The DB-level INSERT-OR-IGNORE in `addAssociation` is the primary correctness
    /// guard against races; the settled set avoids unnecessary write attempts.
    ///
    /// - Parameters:
    ///   - handle: Open estate handle.
    ///   - probeLimit: Maximum item IDs to probe. `nil` = all items.
    ///   - now: Deterministic clock for association `filedAt` timestamps.
    /// - Returns: `AssociateSweepReport` with probed/candidatePairs/written/deduplicated counts.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is not in the registry.
    func associateSweep(
        in handle: EstateHandle,
        probeLimit: Int?,
        now: Date
    ) async throws -> AssociateSweepReport {
        let estate = try estate(for: handle)

        // A missing VectorStore is not an error — the estate simply has no
        // vector index yet. Return a zero report identical to the signal's
        // no-op when the store is absent.
        guard let vectorStore = registeredVectorStore(for: handle) else {
            return AssociateSweepReport(probed: 0, candidatePairs: 0, written: 0, deduplicated: 0)
        }

        // Probe sample: recency-ordered item IDs bounded by `probeLimit`.
        // Int.max → exhausts the table (all items), correct for "everything" coverage.
        let limit = probeLimit ?? Int.max
        // A CorpusKit-tombstoned drawer is not a probe.
        let live = liveContentFilter(for: handle)
        let itemIDs = try await live.live(vectorStore.recentItemIDs(limit: limit))
        guard !itemIDs.isEmpty else {
            return AssociateSweepReport(probed: 0, candidatePairs: 0, written: 0, deduplicated: 0)
        }

        // Durable settled set: load all ACTIVE (non-tombstoned) associations
        // so the sweep does not duplicate existing edges. Tombstoned rows are
        // excluded — a re-sweep may legitimately recreate a deleted association.
        var settledSet: Set<String> = []
        for assoc in try await estate.allAssociations() {
            if let a = assoc.sourceDrawerId, let b = assoc.targetDrawerId,
               assoc.tombstonedAt == nil {
                settledSet.insert(ProximityScanCore.pairKey(a, b))
            }
        }

        // Two-lane kNN scan via shared core.
        // modelID default: "minilm-v6" — the drawer-keyed lane default, same as
        // huntContradictions. Corpus lane 2 mined when a corpus is registered.
        let modelID = "minilm-v6"
        let scan = await ProximityScanCore.candidates(
            in: vectorStore,
            itemIDs: itemIDs,
            modelID: modelID,
            proximityThreshold: VectorSimilaritySignal.defaultProximityThreshold,
            corpus: corpusKits[handle],
            live: live,
            neighboursPerProbe: ProximityScanCore.neighboursPerProbe
        )
        let candidates = scan.pairs

        var written = 0
        var deduplicated = 0
        for pair in candidates {
            let key = ProximityScanCore.pairKey(pair.a, pair.b)
            if settledSet.contains(key) {
                deduplicated += 1
            } else {
                // Write directly through the estate verb surface (B-1 compliant).
                // LocusKit.AssociateFrame disambiguated from GeniusLocusKit.AssociateFrame.
                // Weight: 0.0 — no weight column exists in the associations table;
                // the verb accepts and discards the field.
                let frame = LocusKit.AssociateFrame(a: pair.a, b: pair.b, weight: 0.0)
                do {
                    _ = try await estate.associate(frame, now: now)
                    written += 1
                    // Update settled set in-place to prevent within-pass re-attempts
                    // on the same pair from the other kNN direction.
                    settledSet.insert(key)
                } catch {
                    // Fail-soft: a single write failure (e.g. unknown drawer ID,
                    // transient storage error) does not abort the sweep. The
                    // INSERT-OR-IGNORE guard in addAssociation handles races.
                }
            }
        }

        return AssociateSweepReport(
            probed: itemIDs.count,
            candidatePairs: candidates.count,
            written: written,
            deduplicated: deduplicated
        ,
            nonUniqueProbes: scan.nonUniqueProbes)
    }
}
