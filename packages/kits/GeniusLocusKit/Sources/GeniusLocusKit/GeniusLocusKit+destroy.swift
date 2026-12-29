// GeniusLocusKit+destroy.swift
//
// `destroy`: tear down derived recall state and vectors, then close.
// Part of the estate lifecycle; the design contract is in EstateLifecycle.swift.

import Foundation
import IntellectusLib
import CorpusKit
import CorpusKitProviders
import LocusKit
import PersistenceKit
import SubstrateML
import SynapseKit

public extension GeniusLocusKit {

    /// Tear down an estate's derived recall state and vectors, then close it.
    ///
    /// This disposes of no key and rewrites no canonical row (R-217). The
    /// elevated `mootx01 db delete` owns permanent retirement: it removes the
    /// estate's files and keys under R-13, R-33 and R-217.
    ///
    /// A handle whose `close` is running at entry is refused with
    /// `.estateNotOpen` before any step: that close owns the teardown. A close
    /// (or a close and reopen) of the handle admitted during step 1 is refused
    /// before step 2, so no vector is torn down for a closing or closed estate.
    ///
    /// Teardown sequence:
    ///   1. Calls `Corpus.destroyRecallIndex()` on the registered corpus (if any).
    ///      Must happen BEFORE `close(_:)` because `close` calls `storage.close()`
    ///      to release the SQLite connection, and the corpus teardown needs the
    ///      connection open to execute its SQL DELETE operations.
    ///   2. Calls `VectorStore.destroyAllVectors()` on the registered vector store
    ///      (if any), for the same reason — before the storage connection is closed.
    ///      WHOLE-ESTATE PRECONDITION (R-239): this is the ONLY
    ///      shared-lifecycle path allowed to use the broad whole-table vector
    ///      teardown, and only because the estate itself is being destroyed —
    ///      every row in this estate's vectors table belongs to the estate, the
    ///      estate is closed and deregistered immediately after (step 3). The
    ///      elevated `mootx01 db delete` separately removes files and keys.
    ///      Recall-index lifecycle paths
    ///      (engine destroyRecallIndex, legacy Corpus destroyRecallIndex,
    ///      migration teardown) are all ownership-scoped and never call it.
    ///   3. Calls `close(_:)`, which drops every per-estate registry entry and
    ///      closes the storage GLK retained for the handle, releasing the SQLite
    ///      connection. It flushes nothing: `LocusKit.Estate.close()` is a no-op.
    ///      If the handle was already closed or never opened at entry, this
    ///      step is skipped. If it was open at entry and another call closed
    ///      it (or is closing or reopened it) during steps 1–2, destroy throws
    ///      `.estateNotOpen` rather than report it destroyed.
    ///
    /// Attached CorpusKit has no content or passage table. This call destroys
    /// only its derived recall state; canonical Drawer content remains under
    /// LocusKit ownership until the estate backing store itself is erased.
    ///
    /// - Parameters:
    ///   - storage: Not read. Teardown acts on the corpus and vector store
    ///     registered for `handle`, and `close(_:)` closes the storage GLK
    ///     retained for `handle`, whatever instance is passed here.
    ///   - corpusStorage: Not read, for the same reason as `storage`.
    ///   - handle: The estate handle to destroy.
    /// - Throws: `.estateNotOpen` if a `close` of the handle is running at
    ///   entry, or if a handle open at entry was closed, is closing or was
    ///   reopened by another call during steps 1–2; otherwise any error from
    ///   `close(_:)` or sub-store teardown.
    func destroy(
        storage: any Storage,
        corpusStorage: (any Storage)? = nil,
        handle: EstateHandle
    ) async throws {
        if closingHandles.contains(handle) {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        // Nil when the handle is not open at entry; steps 2 and 3 check the
        // handle is still this open after step 1's await.
        let generation = derivedRebuildGenerations[handle]
        // Capture the registered corpus and vector store BEFORE close() drops them
        // from the registries.
        let corpus = corpusKits[handle]
        let vectorStore = vectorStores[handle]

        // Step 1: Destroy the Corpus recall index (BM25 + internal vectors) BEFORE
        // calling close(). close() calls storage.close(), which releases the
        // SQLite connection. Sub-store teardown must happen while the connection is
        // still open so the corpus and vector store SQL writes (DELETE rows, clear
        // BM25 index) can complete. Order matters:
        //   sub-store teardown → close() → storage connection released
        //
        // The corpus and vector store are removed from the registry by close() (step 3),
        // but we captured them above so we still hold live references for teardown.
        if let corpus = corpus {
            do {
                try await corpus.destroyRecallIndex()
                GLKLog.kit.info(
                    "destroy: Corpus recall index cleared for \(handle.estateUUID, privacy: .public)"
                )
            } catch {
                // Rethrown: destroy stops here, so VectorStore teardown and close()
                // do not run for this call.
                GLKLog.kit.error(
                    "destroy: Corpus recall index teardown failed for \(handle.estateUUID, privacy: .public): \(error, privacy: .public)"
                )
                throw GeniusLocusKitError.underlyingEstateFailure(
                    reason: "Corpus destroy failed: \(error)"
                )
            }
        }

        // Step 2: Destroy the vectors in the registered VectorStore. For a GLK
        // estate this is the Corpus's shared store (see wireSubstores).
        if let vectorStore = vectorStore {
            // A close (or a close and reopen) admitted during step 1 leaves
            // these vectors to that close; none is torn down here.
            guard isStillOpen(handle, since: generation) else {
                throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
            }
            do {
                try await vectorStore.destroyAllVectors()
                GLKLog.kit.info(
                    "destroy: VectorStore cleared for \(handle.estateUUID, privacy: .public)"
                )
            } catch {
                GLKLog.kit.error(
                    "destroy: VectorStore teardown failed for \(handle.estateUUID, privacy: .public): \(error, privacy: .public)"
                )
                throw GeniusLocusKitError.underlyingEstateFailure(
                    reason: "VectorStore destroy failed: \(error)"
                )
            }
        }

        // Step 3: Close the estate through the standard coordinator path.
        // This drops every per-estate registry entry (registry, corpusKits,
        // vectorStores, mountStates, storages, etc.) and closes the storage GLK
        // retained for the handle, releasing the SQLite connection. It flushes
        // nothing: LocusKit.Estate.close() is a no-op.
        // Sub-store teardown (steps 1–2) must complete before this call.
        // A handle closed or never opened at entry (no generation) skips the
        // close; one open at entry that another call closed, is closing or
        // reopened during steps 1–2 is refused rather than reported destroyed.
        if isStillOpen(handle, since: generation) {
            try await close(handle)
        } else if generation != nil {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }

        GLKLog.kit.info("destroyed estate \(handle.estateUUID, privacy: .public)")
    }
}
