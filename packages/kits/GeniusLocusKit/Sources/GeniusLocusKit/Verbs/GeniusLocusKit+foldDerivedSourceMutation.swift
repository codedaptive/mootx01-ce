import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import CryptoKit
import CorpusKit
import EngramLib
import FactExtractionKit
import LocusKit
import PersistenceKit
import SynapseKit
import SubstrateTypes

public extension GeniusLocusKit {
    /// Attempts the post-commit centroid fold makes before it settles for the
    /// durable repair marker. The fold re-reads every lane row it touches on
    /// each attempt, so a retry after a lost race is exact. A race is lost
    /// only while another fold (a span-encode drain folding a sibling drawer)
    /// commits between this fold's read and its commit; the sibling's commit
    /// is finished by the time the retry reads, so three attempts clear the
    /// contention without holding the verb behind a busy drain. The impatient
    /// capture's inline fold (`foldCapturedDrawerCentroids`) makes the same
    /// number of attempts; its concurrent fold is the drain worker's.
    internal static let derivedCentroidFoldAttempts = 3

    /// Fold derived state only after the canonical write succeeds. Retained
    /// centroid addends carry the old ancestry, so refused writes never erase
    /// contributions.
    ///
    /// By the time this runs the mutation has COMMITTED. A lost centroid
    /// race and the SSC and corpus steps below are therefore no reason to
    /// report the mutation as failed (the errors listed last still are):
    /// - The centroid fold is an optimistic, fenced commit. A lost race is
    ///   retried (`derivedCentroidFoldAttempts`); if every attempt loses, the
    ///   estate keeps the durable centroid repair marker (the drawer is owed a
    ///   fold, settled by the next rebuild) and this returns normally. A
    ///   marker write that loses its swap to another dirty token leaves the
    ///   estate owed just the same.
    /// - The SSC-fact write and the corpus re-index of a content change run
    ///   whatever the centroid outcome, so a centroid failure cannot leave a
    ///   content change half-applied.
    /// Still thrown: a wing-lexicon fold failure (before anything else runs),
    /// a corpus re-index failure, and a centroid failure that is not a lost
    /// race or a marker that meets a clean token on every attempt (both after
    /// the SSC facts and the corpus re-index have run).
    internal func foldDerivedSourceMutation(_ handle: EstateHandle, previous: Drawer?,
        current: Drawer?, now: Date) async throws {
        do {
            try await foldWingLexiconMutation(handle, previous: previous, current: current, now: now)
            guard let sourceID = current?.id ?? previous?.id else { return }
            var centroidFailure: (any Error)?
            if vectorStores[handle] != nil {
                do {
                    try await foldCommittedSourceCentroids(handle, sourceID: sourceID,
                        contentUnchanged: current != nil && previous?.content == current?.content, now: now)
                } catch { centroidFailure = error }
            }
            if let current, let previous, previous.content != current.content,
               let corpus = corpusKits[handle] {
                await writeSSCFacts(handle: handle, drawer: current, now: now)
                try await corpus.enqueueChange(.upsert(id: current.id, revision: 1,
                    digest: CorpusContentDigest.digest(current.content)), cursor: nil, writeInstant: now)
            }
            if let centroidFailure { throw centroidFailure }
        } catch let error as GeniusLocusKitError {
            throw error
        } catch let error as CancellationError {
            throw error
        } catch {
            throw VerbError.underlyingEstateFailure(verb: "foldDerivedSourceMutation", reason: "\(error)")
        }
    }

    /// The centroid half of `foldDerivedSourceMutation`. An unchanged content
    /// folds (replacing the retained old-ancestry addend atomically); a
    /// changed or removed content subtracts the source. Each failed attempt
    /// has already marked the estate's centroids dirty inside
    /// `fold`/`removeContainerCentroidSources`; after the last lost race the
    /// marker is written once more with `try`. Returning normally means the
    /// estate is owed a rebuild (the marker was written, or another dirty
    /// token already stands); a marker that fails throws.
    private func foldCommittedSourceCentroids(_ handle: EstateHandle, sourceID: String,
        contentUnchanged: Bool, now: Date) async throws {
        for attempt in 1...Self.derivedCentroidFoldAttempts {
            do {
                if contentUnchanged {
                    try await foldContainerCentroidSources(handle, sourceIDs: [sourceID], now: now)
                } else {
                    try await removeContainerCentroidSources(handle, sourceIDs: [sourceID], now: now)
                }
                return
            } catch is CancellationError where !Task.isCancelled {
                // Lost the fenced commit to a concurrent fold. Retry, or
                // leave the drawer owed a fold once the attempts run out.
                if attempt == Self.derivedCentroidFoldAttempts {
                    try await markContainerCentroidsDirty(handle, now: now)
                }
            }
        }
    }
}
