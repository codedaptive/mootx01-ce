// GeniusLocusKit+activeEncoderModelRecord.swift
//
// The active encoder_models row of an estate (encoder activation: GeniusLocusKit+EncoderActivation.swift).

import Foundation
import MootProductIdentity
import OSLog
import CorpusKit
import LocusKit
import CorpusKitProviders

public extension GeniusLocusKit {

    // MARK: - Activation

    /// The active `encoder_models` row for `handle`, read strictly: `nil`
    /// when the encoder registry holds no active row, and a throw when the
    /// handle is not in the estate registry (stale or mid-close:
    /// `GeniusLocusKitError.estateNotOpen`) or the encoder registry read
    /// fails. There is no substitute model: a caller that gets `nil` or an
    /// error has no encoder for this estate.
    ///
    /// When the `testActiveEncoderModelRecord` seam is set, its answer is
    /// returned before the open check, so a handle that is not open does not
    /// throw `estateNotOpen`.
    func activeEncoderModelRecord(for handle: EstateHandle) async throws -> EncoderModelRow? {
        if let read = testActiveEncoderModelRecord { return try await read(handle) }
        return try await EncoderModelStore(storage: try openStorage(handle)).active()
    }
}
