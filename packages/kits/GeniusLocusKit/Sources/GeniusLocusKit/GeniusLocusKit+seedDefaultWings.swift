// GeniusLocusKit+seedDefaultWings.swift
// `seedDefaultWings`: idempotent default-wing seeding (contract in EstateLifecycle.swift).

import Foundation
import IntellectusLib
import CorpusKit
import CorpusKitProviders
import LocusKit
import PersistenceKit
import SubstrateML
import SynapseKit

public extension GeniusLocusKit {

    /// Idempotently seed the seven default wings on an open estate.
    ///
    /// This is the single seam that owns the default-wing seeding loop. Both the
    /// `provision` path (fresh estate) and the `mootx01 serve` open path (bare
    /// re-open of an existing estate) call this method so every served estate
    /// always has its wings, regardless of whether it was created via `provision`
    /// or by the bare `Estate.create` + `open` path.
    ///
    /// **Idempotency contract:** for each wing, the method reads the estate's
    /// existing `AI_Charter_Hint` drawers once before the loop. Wings whose hint
    /// drawer already exists are skipped silently. Calling this method multiple
    /// times on the same estate — even concurrently across process restarts — is
    /// therefore safe: at most one hint drawer per wing will ever exist.
    ///
    /// The method delegates per-wing filing to `LocusKit.Estate.seedWing`, which
    /// inserts unconditionally (not idempotent by itself). The outer check here
    /// provides the idempotency boundary.
    ///
    /// **Encode routing:** when a Corpus is registered, hint drawers are
    /// indexed INLINE through the encode path — the same facts/index/
    /// fingerprint transform a queued drawer receives at drain — so seeding
    /// returns with the estate settled. Every hint in the `AI_Charter_Hint`
    /// room goes through the transform on every open: the engine's
    /// idempotence gate (content digest) turns a re-index of an unchanged
    /// hint into one digest compare, and the facts and fingerprint writes
    /// are upserts, so re-opening an estate does no queue work. (The room
    /// predicate deliberately does NOT key on `hintAddedBy`, which is
    /// provenance-only.)
    ///
    /// - Parameters:
    ///   - handle: An open estate handle in the coordinator's registry.
    ///   - now: Write timestamp for any hints that are seeded. Pass `Date()`
    ///     from the serve open path (an app entry point — calling `Date()` here
    ///     is acceptable). Pass a specific value in tests for determinism.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale;
    ///   substrate errors if a `seedWing` write fails.
    func seedDefaultWings(for handle: EstateHandle, now: Date) async throws {
        // Whether to seed charters at all is the caller's decision: a served
        // registered estate seeds them, a transient estate (benchmark corpus,
        // scratch) does not call this, so it holds exactly what was imported.
        // No environment variable decides it.
        let locusEstate = try estate(for: handle)

        // Read the existing drawers once — `allDrawers()` is a full corpus scan
        // but estates are typically small (7 hints + user content) and this is
        // called once per open, not per request. Already-seeded wings are
        // identified by finding drawers in room hintRoom ("AI_Charter_Hint").
        // Resolve parentNodeId → wing name from the node tree for each hint drawer.
        let existing = try await locusEstate.allDrawers()
        let allNodeIds = Array(Set(existing.map(\.parentNodeId)))
        let allNodeNames = try await locusEstate.resolveNodeNames(parentNodeIds: allNodeIds)
        let seededWings = Set(
            existing
                .filter { allNodeNames[$0.parentNodeId]?.room == LocusKit.hintRoom }
                .compactMap { allNodeNames[$0.parentNodeId]?.wing }
        )

        // The hint drawer is stamped with the corpus's primary model id when a
        // corpus is registered. Provision and the serve open path both wire the
        // Corpus BEFORE calling this. The sentinel below
        // is reached only for a corpus-less estate (a LocusOnly estate, which has
        // no semantic lane, or a bare serve open before wiring); such a drawer is
        // row-only and is re-stamped under the real model on the next reindex.
        let embeddingModelID: String
        if let corpus = corpusKits[handle] {
            embeddingModelID = await corpus.modelID
        } else {
            embeddingModelID = "estate-provision"
        }

        // Seed each wing that is not yet present. A bare `Estate.create` + `open`
        // estate can lack wings, and this loop fills them in. For estates already
        // seeded via `provision`, this loop is a no-op.
        var seededCount = 0
        for wing in LocusKit.defaultWings where !seededWings.contains(wing.name) {
            try await locusEstate.seedWing(
                wing.name,
                hint: wing.hint,
                addedBy: LocusKit.hintAddedBy,
                embeddingModelID: embeddingModelID,
                now: now
            )
            seededCount += 1
        }

        // Encode routing: hint drawers are indexed INLINE through the encode
        // path (the transform a queued drawer gets at drain, without the queue),
        // so seeding returns with the estate settled: BM25/vector indexed,
        // fingerprinted, the young fallback basis converged, and nothing races the
        // first user capture. No drain worker or lease is needed at open. Runs
        // AFTER the seeding loop so it covers hints seeded now and by an earlier
        // open; every step is idempotent. Skipped when no Corpus is registered;
        // reindex picks those hints up once one exists.
        if let corpus = corpusKits[handle] {
            // Re-scan when the loop seeded new hints (they are not in
            // `existing`); otherwise reuse the scan from the idempotence check.
            let drawers = seededCount > 0 ? try await locusEstate.allDrawers() : existing
            let nodeIds = Array(Set(drawers.map(\.parentNodeId)))
            let nodeNames = try await locusEstate.resolveNodeNames(parentNodeIds: nodeIds)
            var settled = 0
            for hint in drawers
            where nodeNames[hint.parentNodeId]?.room == LocusKit.hintRoom
                && !hint.content.isEmpty {
                // SSC facts BEFORE the index: the corpus adapter reads the
                // column when it composes the BM25 document (contract §6).
                await writeSSCFacts(handle: handle, drawer: hint, now: now)
                // Index (BM25 + vector lanes) through the engine's direct
                // path; the post-ingest settle inside indexContent keeps the
                // young basis covering the growing corpus.
                _ = try await corpus.indexContent(id: hint.id, now: hint.filedAt)
                // The encode rider's lane write, inline, with the seeding
                // `now` threaded for determinism.
                try await writeStructuralFingerprint(
                    handle: handle, drawerID: hint.id, content: hint.content, now: now)
                settled += 1
            }
            if settled > 0 {
                GLKLog.kit.info(
                    "seedDefaultWings: indexed \(settled, privacy: .public) hint drawer(s) inline"
                )
            }
        }

        if seededCount > 0 {
            GLKLog.kit.info(
                "seedDefaultWings: seeded \(seededCount, privacy: .public) wings for \(handle.estateUUID, privacy: .public) (\(LocusKit.defaultWings.count - seededCount, privacy: .public) already present)"
            )
        } else {
            GLKLog.kit.debug(
                "seedDefaultWings: all \(LocusKit.defaultWings.count, privacy: .public) wings already present for \(handle.estateUUID, privacy: .public) — no-op"
            )
        }
    }
}
