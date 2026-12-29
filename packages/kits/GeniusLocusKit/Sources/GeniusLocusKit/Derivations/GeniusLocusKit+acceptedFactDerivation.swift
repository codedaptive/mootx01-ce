import FactExtractionKit
import Foundation
import LocusKit
import os
import PersistenceKit
import SubstrateTypes

extension GeniusLocusKit {
    /// Current-source accepted fact result; unresolved legacy work returns nil.
    public func acceptedFactDerivation(_ handle: EstateHandle, sourceID: String) async throws -> DerivationResult? {
        guard registry[handle] != nil, let storage = storages[handle],
              let source = try await estate(for: handle).getDrawers(ids: [sourceID]).first,
              source.isFactExtractionSource else { return nil }
        guard try await FactDerivationBindingStore.hasProtocolSchema(storage: storage,
            acceptanceSource: GLKFactDerivationAcceptanceSource(storage: storage)) else { return nil }
        let derivations = DerivationStore(storage: storage)
        let estateID = handle.estateUUID.uuidString.lowercased()
        if factExtractors[handle] == nil || factExtractors[handle] is any ShapedFactExtractor {
            let typed = try await derivations.accepted(workKey: FactDerivationAdapter.typedWorkKey(estateID: estateID, source: source))
            if typed != nil || factExtractors[handle] != nil { return typed }
        }
        return try await derivations.accepted(workKey: FactDerivationAdapter.workKey(estateID: estateID, source: source))
    }
}
