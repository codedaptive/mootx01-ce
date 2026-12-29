// Corpus+Providers.swift
//
// Provider resolution: `defaultProvider` and `resolveProvider`.

import ConvergenceKit
import ConvergenceKitFederation
import EngramLib
import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import PersistenceKit
import PersistenceKitSQLite
import Synchronization
import QueueKit
import SubstrateLib
import SubstrateML
import SubstrateTypes
import SynapseKit

extension Corpus {
    /// The default signal's serving provider — `slots[0].provider`.
    ///
    /// The single-signal entry points read through this accessor so existing
    /// callers see exactly the first held provider, identical to the
    /// single-provider behaviour. `slots` is never empty (every init
    /// builds at least one slot), so the force-unwrap of `first` cannot trap.
    package var defaultProvider: any EmbeddingProvider {
        // swiftlint:disable:next force_unwrapping — slots is never empty (init invariant)
        slots.first!.provider
    }

    /// Resolve the serving provider, the empty-basis factory, and the maintained-
    /// counts accumulator on open.
    ///
    /// Used by both inits. Outcomes:
    ///   - Not trainable: serve `freshProvider`; no factory, no accumulator.
    ///   - Trainable, no persisted basis: serve `freshProvider` (untrained).
    ///   - Trainable, basis persisted: reconstruct the trained provider from the
    ///     persisted blob and serve THAT (so the dense lane is trained-ready).
    ///
    /// For EVERY trainable slot — both cases — the empty-basis factory is captured
    /// (`freshProvider.serializeBasis()` on the untrained provider) so `reindex`
    /// can always rebuild a from-scratch trainable provider, INCLUDING after a
    /// restart. The dedicated counts accumulator is
    /// a SEPARATE fresh trainable provider, restored from the persisted counts
    /// table if a row exists; it is held apart from the serving provider so
    /// growing the maintained vocabulary never desyncs an LSA serving basis.
    ///
    /// Reconstruction routes through the carried provider's
    /// `TrainableEmbeddingBasis.reconstructBasis(from:)` witness — CorpusKit core
    /// never names the concrete provider type, so layering (providers → core) is
    /// preserved. A corrupt blob throws `decodingFailure` rather than silently
    /// serving an untrained provider.
    ///
    /// Format-version skew is the one exception, handled BEFORE decoding: when
    /// the persisted blob carries this provider's magic under another format
    /// version (`BasisBlobFrame.isStaleVersion`), the estate was written by an
    /// earlier codec. The stale-basis vectors are never matched
    /// against queries pooled the new way.
    ///
    /// Returns, besides the slot fields, `servedBasis`: the persisted blob the
    /// serving provider was reconstructed from (nil when untrained), so the
    /// caller can derive the basis-generation digest without a second load.
    // Internal — not private — so the shared-content `CorpusContentEngine`
    // resolves providers through the SAME open-time logic (one engine, not
    // a fork).
    static func resolveProvider(
        freshProvider: any EmbeddingProvider,
        isTrainable: Bool,
        basisStore: BasisStore,
        countsStore: CorpusProviderCountsStore
    ) async throws -> (
        provider: any EmbeddingProvider,
        freshBasisBlob: Data?,
        countsAccumulator: (any TrainableEmbeddingBasis)?,
        countsDocumentCount: Int,
        servedBasis: Data?
    ) {
        guard isTrainable, let trainable = freshProvider as? any TrainableEmbeddingBasis else {
            return (freshProvider, nil, nil, 0, nil)
        }
        // The empty-basis factory: the untrained fresh provider's serialized
        // basis, captured for every trainable slot so reindex can always train
        // from scratch.
        let factoryBlob = trainable.serializeBasis()

        // The maintained-counts accumulator: a distinct fresh trainable provider,
        // reconstructed from the empty factory, restored from the counts table if
        // a row exists. Distinct from the serving provider (LSA desync rule).
        guard let accumulator = try trainable.reconstructBasis(from: factoryBlob)
            as? any TrainableEmbeddingBasis else {
            throw CorpusKitError.notTrainable(
                "reconstructed counts accumulator is not trainable — basis seam invariant violated")
        }
        var accumulatorDocCount = 0
        if let counts = try await countsStore.load(
            modelID: freshProvider.modelID,
            modelVersion: freshProvider.modelVersion
        ) {
            // restoreCounts prefers term rows and falls back to the blob, so an estate that
            // predates the term table rehydrates from the blob and converts on its next
            // persist. No bulk migration runs here, because the open path must stay cheap on
            // a multi-gigabyte estate.
            try await countsStore.restoreCounts(
                into: accumulator,
                modelID: freshProvider.modelID,
                modelVersion: freshProvider.modelVersion)
            accumulatorDocCount = counts.documentCount
        }

        // Serving provider: the trained provider when a CURRENT basis is
        // persisted, else the untrained fresh provider.
        if let persisted = try await basisStore.load(
            modelID: freshProvider.modelID,
            modelVersion: freshProvider.modelVersion
        ) {
            if BasisBlobFrame.isStaleVersion(persisted: persisted.basis, current: factoryBlob) {
                let persistedVersion = BasisBlobFrame.formatVersion(of: persisted.basis) ?? 0
                let currentVersion = BasisBlobFrame.formatVersion(of: factoryBlob) ?? 0
                corpusLog.error(
                    "basis for \(freshProvider.modelID, privacy: .public)@\(freshProvider.modelVersion, privacy: .public) is format v\(persistedVersion, privacy: .public); this build writes v\(currentVersion, privacy: .public). Serving the slot untrained until a retrain publishes a current basis.")
                return (freshProvider, factoryBlob, accumulator, accumulatorDocCount, nil)
            }
            let restored = try trainable.reconstructBasis(from: persisted.basis)
            return (restored, factoryBlob, accumulator, accumulatorDocCount, persisted.basis)
        }
        return (freshProvider, factoryBlob, accumulator, accumulatorDocCount, nil)
    }
}
