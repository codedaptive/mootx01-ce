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
    // MARK: - Encoder-lane scrub (expunge step 2 + integrity sweep)

    /// Model ids whose int8 span rows must be deleted when a drawer leaves
    /// `handle` on erase (`scrubEncoderLanes`): the lanes
    /// `encoderLaneModelIDsStrict(for:)` names. When that read throws (the
    /// encoder registry read failed, or the handle is not open), the
    /// registered encoder alone is the source, so erase still scrubs the
    /// live lane.
    func encoderLaneModelIDs(for handle: EstateHandle) async -> [String] {
        if let ids = try? await encoderLaneModelIDsStrict(for: handle) {
            return ids
        }
        return registeredSpanEncoder(for: handle).map { [$0.spec.modelID] } ?? []
    }

    /// Every encoder lane of `handle` that may own span rows for an item:
    /// every `encoder_models` registry row (a model that was active earlier
    /// in the estate's life may still own span rows for the item) plus the
    /// encoder registered for this session. Registry order (ascending model
    /// id) with the registered id appended when absent. A retired kg-fact's rows are
    /// deleted under these lanes (`deleteFactVectors`), which may clear its
    /// bit 14 only when the registry read succeeded, so nothing here falls back.
    ///
    /// - Throws: `GeniusLocusKitError.estateNotOpen` when the handle is not
    ///   in the estate registry (closed or mid-close), and the encoder
    ///   registry read's own error when `EncoderModelStore.all()` fails.
    func encoderLaneModelIDsStrict(for handle: EstateHandle) async throws -> [String] {
        var ids = try await EncoderModelStore(storage: try openStorage(handle)).all().map(\.modelID)
        if let registered = registeredSpanEncoder(for: handle)?.spec.modelID,
           !ids.contains(registered) {
            ids.append(registered)
        }
        return ids
    }
}
