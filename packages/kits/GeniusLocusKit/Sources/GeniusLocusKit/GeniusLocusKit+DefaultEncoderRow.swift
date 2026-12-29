// GeniusLocusKit+DefaultEncoderRow.swift
//
// The bundled encoder's seed row and its seeding (encoder activation: GeniusLocusKit+EncoderActivation.swift).

import Foundation
import MootProductIdentity
import OSLog
import CorpusKit
import LocusKit
import CorpusKitProviders

public extension GeniusLocusKit {

    // MARK: - Default encoder row

    /// The bundled encoder (`EncoderModelSeed`, arctic-embed-s-w60) as an
    /// `encoder_models` row. The one construction site for the seed row:
    /// activation seeds it at open and the upgrade backfill seeds it over
    /// a closed estate's storage.
    static func defaultEncoderModelRow(isActive: Bool) -> EncoderModelRow {
        EncoderModelRow(
            modelID: EncoderModelSeed.modelID,
            modelVersion: EncoderModelSeed.modelVersion,
            dim: EncoderModelSeed.dim,
            queryPrefix: EncoderModelSeed.queryPrefix,
            docPrefix: EncoderModelSeed.docPrefix,
            pooling: EncoderModelSeed.pooling == "cls" ? .cls : .mean,
            tokenizerHash: EncoderModelSeed.tokenizerHash,
            windowWords: EncoderModelSeed.windowWords,
            overlapDivisor: EncoderModelSeed.overlapDivisor,
            maxSpans: EncoderModelSeed.maxSpans,
            maxSequence: EncoderModelSeed.maxSequence,
            isActive: isActive)
    }

    /// Seed the bundled encoder as the active row when `registry` holds no
    /// active row; `true` when a row was written. An estate that already
    /// carries an active row keeps it: a later audition winner is a row swap
    /// through `EncoderModelStore.activate(modelID:)`, never a reseed.
    static func seedDefaultEncoderModel(in registry: EncoderModelStore) async throws -> Bool {
        guard try await registry.active() == nil else { return false }
        try await registry.upsert(defaultEncoderModelRow(isActive: true))
        return true
    }

    /// `seedDefaultEncoderModel(in:)` over the estate's own storage
    /// (`openStorage`), with the open checked again between the active-row
    /// read and the seed write. Throws `GeniusLocusKitError.estateNotOpen`
    /// for a handle not in the registry (stale or mid-close), and when the
    /// estate closes (or closes and reopens) during a read that finds no
    /// active row: nothing is seeded then.
    @discardableResult
    func seedDefaultEncoderModelIfAbsent(for handle: EstateHandle) async throws -> Bool {
        let registry = EncoderModelStore(storage: try openStorage(handle))
        let openGeneration = derivedRebuildGenerations[handle] // read before any await
        guard try await registry.active() == nil else { return false }
        guard isStillOpen(handle, since: openGeneration) else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        try await registry.upsert(Self.defaultEncoderModelRow(isActive: true))
        return true
    }
}
