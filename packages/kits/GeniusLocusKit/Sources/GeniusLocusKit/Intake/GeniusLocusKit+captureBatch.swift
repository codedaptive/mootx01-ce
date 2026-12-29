// Over 150 lines: captureBatch(_:_:now:) is one function; splitting its body would be a logic change.

import CorpusKit
import EideticLib
import Foundation
import LocusKit
import PersistenceKit
import SubstrateML

public extension GeniusLocusKit {
    // MARK: - captureBatch — GLK_BATCH1

    /// File a batch of drawers into the estate addressed by `handle` inside a
    /// single SQLite transaction.
    ///
    /// ## Performance contract
    ///
    /// All frames are FDC-classified upfront (one pass). Then a single
    /// `BEGIN IMMEDIATE` is opened on the estate's row store, every drawer row
    /// is inserted without per-row fsync, and the transaction is committed once.
    /// For a ~40 K-drawer palace import this reduces wall-clock time from
    /// ~34 min (per-item autocommit) to ~30 sec.
    ///
    /// ## Encode queue
    ///
    /// `captureBatch` intentionally skips the encode queue. The caller (VaultKit
    /// import) is a bulk-import path; semantic indexing of the imported corpus
    /// is expected to run via a subsequent `moot_reindex` + `moot_dream` cycle.
    ///
    /// ## Atomicity
    ///
    /// If any frame fails, LocusKit rolls the batch transaction back: no drawer,
    /// flip, tunnel or audit event of the batch is persisted. Wing and room
    /// nodes created on demand before the transaction stay (LOCUSKIT_SPEC B-1a);
    /// node creation is idempotent, so re-running the frames one at a time is
    /// safe. A `LocusKitError` or a `StorageError` from the batch write is
    /// remapped through `remap` with verb `"captureBatch"`; a `StorageError`
    /// becomes `VerbError.underlyingStorageFailure` with its class, as in the
    /// Rust port. The wing-lexicon fold runs after the batch commits: its error
    /// propagates unchanged and the drawers stay stored.
    ///
    /// - Parameters:
    ///   - handle: The estate to capture into. Must be open.
    ///   - frames: The capture frames to insert.
    ///   - now: The caller's batch instant. Each row's filed time is its
    ///     `captureDate` if set, otherwise `now`.
    /// - Returns: The stored drawers in insertion order.
    /// - Throws: `GeniusLocusKitError.estateQuiesced` for a quiesced or draining
    ///   estate; `GeniusLocusKitError.estateNotOpen` for a stale handle;
    ///   `VerbError` mapped by `remap` on a LocusKit failure, including typed
    ///   discipline refusals; `VerbError.underlyingStorageFailure` on a storage
    ///   failure, with class `.transactionConflict` if a transaction is already
    ///   open; the wing-lexicon fold's own error, unchanged.
    @discardableResult
    func captureBatch(
        _ handle: EstateHandle,
        _ frames: [CaptureFrame],
        now: Date
    ) async throws -> [Drawer] {
        // Quiesce gate: reject captureBatch on quiesced or draining estates
        // before any write. Without this guard a batch on a quiesced estate
        // would silently proceed to the LocusKit insertCaptureBatch
        // transaction, bypassing the estate lifecycle fence.
        try requireMounted(handle, verb: "captureBatch")
        guard !frames.isEmpty else { return [] }

        // Batch capture must preserve the same lattice anchoring guarantee as
        // the normal capture path: classifiable sentinel frames are anchored
        // before storage so latticeSubtree grants never authorize them under
        // the wrong UDC scope. Explicit non-sentinel anchors are preserved.
        // Parallel FDC classify.
        //
        // Fan the string/hashmap-bound classify across cap workers: each frame is
        // independent, and EideticLib.lookup(_:contentKind:) is a pure read over
        // the immutable pinned codebook — concurrent calls are safe.
        //
        // CaptureFrame is Sendable. Results yielded as (Int, CaptureFrame) tuples
        // and gathered by index, giving byte-identical output to the serial version.
        //
        // Shape mirrors CorpusKit.boundedConcurrentMap: chunked withTaskGroup,
        // cap = activeProcessorCount, serial fast-path for small batches.
        let cap = ProcessInfo.processInfo.activeProcessorCount

        // Single classify step as a @Sendable closure, shared by the serial
        // fast-path and the concurrent addTask body.
        let classifyOneFrame: @Sendable (CaptureFrame) -> CaptureFrame = { frame in
            guard frame.latticeAnchor.udcCode == GeniusLocusKit.unclassifiedSentinel,
                  !frame.content.isEmpty else {
                return frame
            }
            // The content-kind lookup never records novel tokens, so batch
            // import content does not reach the plaintext pool pipeline.
            let contentKind: EideticContentKind = frame.kind == .code ? .code : .text
            let anchor = EideticLib.lookup(frame.content, contentKind: contentKind)
            guard !anchor.code.isEmpty else {
                // UNRESOLVED: content could not be classified. Leave sentinel.
                return frame
            }
            var classified = frame
            classified.latticeAnchor = LatticeAnchor(
                udcCode: anchor.code,
                udcFacets: frame.latticeAnchor.udcFacets,
                wikidataQID: anchor.wikidataQID,
                wikidataQidsSecondary: frame.latticeAnchor.wikidataQidsSecondary
            )
            return classified
        }

        let classifiedFrames: [CaptureFrame]
        if frames.count <= cap {
            // Serial fast-path: avoid TaskGroup overhead for batches no larger
            // than the worker cap.
            classifiedFrames = frames.map { classifyOneFrame($0) }
        } else {
            // Fan-out across cap workers, chunked. Chunk size == cap keeps exactly
            // cap tasks in flight per barrier — identical shape to CorpusKit's
            // boundedConcurrentMap. Results gathered by index so output order is
            // byte-identical to the serial version.
            var results = [CaptureFrame?](repeating: nil, count: frames.count)
            var start = 0
            while start < frames.count {
                let end = min(start + cap, frames.count)
                await withTaskGroup(of: (Int, CaptureFrame).self) { group in
                    for i in start..<end {
                        let frame = frames[i]
                        group.addTask { (i, classifyOneFrame(frame)) }
                    }
                    for await (i, classified) in group {
                        results[i] = classified
                    }
                }
                start = end
            }
            classifiedFrames = results.map { $0! }
        }
        let estateObj = try estate(for: handle)
        // Storage failures are remapped as well as LocusKit failures, so import
        // callers read the storage class from VerbError.underlyingStorageFailure.
        let drawers: [Drawer]
        do {
            drawers = try await estateObj.captureBatch(classifiedFrames, now: now)
        } catch let error as LocusKitError {
            throw remap(verb: "captureBatch", estateID: handle.estateUUID.uuidString, error: error)
        } catch let error as StorageError {
            throw remap(verb: "captureBatch", estateID: handle.estateUUID.uuidString, error: error)
        }
        // SSC facts (contract sheet §6) for every imported drawer, written
        // after the batch commit and before the caller's `moot_reindex` builds
        // the BM25 documents from the column. The facts are a pure function
        // of content, so they are computed with the same fan-out as the
        // classify pass above; the writes are per-row updates like the
        // post-insert fingerprint rollup LocusKit already performs.
        let facts: [String?]
        if drawers.count <= cap {
            facts = drawers.map { EnrichmentStage.facts(forContent: $0.content) }
        } else {
            var results = [String??](repeating: nil, count: drawers.count)
            var start = 0
            while start < drawers.count {
                let end = min(start + cap, drawers.count)
                await withTaskGroup(of: (Int, String?).self) { group in
                    for i in start..<end {
                        let content = drawers[i].content
                        group.addTask { (i, EnrichmentStage.facts(forContent: content)) }
                    }
                    for await (i, value) in group {
                        results[i] = .some(value)
                    }
                }
                start = end
            }
            facts = results.map { $0! }
        }
        for (drawer, value) in zip(drawers, facts) where !drawer.content.isEmpty {
            do {
                _ = try await estateObj.setSSCFacts(value, for: drawer.id, now: now)
            } catch {
                GLKLog.kit.warning("ssc_facts write failed for imported drawer \(drawer.id, privacy: .public): \(error, privacy: .public)")
            }
        }
        for drawer in drawers {
            try await foldWingLexiconMutation(handle, previous: nil, current: drawer, now: now)
        }
        return drawers
    }
}
