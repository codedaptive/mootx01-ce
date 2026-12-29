import CorpusKitProviders
import Foundation
import GeniusLocusKit
import ModelRuntimeKit

/// Connect existing encoder/scorer lifetimes to the same process admission
/// ledger used by fact extraction. No native model is loaded by installation.
public enum ProductRuntimeAccounting {
    public static func context(ownerID: String = "product") -> RuntimeModelAccountingContext? {
        #if os(macOS) && canImport(CoreAI)
        let manager = ProcessModelRuntime.manager
        return RuntimeModelAccountingContext(ownerID: ownerID, register: { estimate in
            try await manager.registerExternalAllocation(ExternalRuntimeAllocation(
                id: estimate.id, ownerID: estimate.ownerID,
                estimatedPeakBytes: estimate.estimatedPeakBytes))
        }, release: { id in await manager.releaseExternalAllocation(id: id) })
        #else
        return nil
        #endif
    }

    public static func install(on kit: GeniusLocusKit) async {
        await kit.setRuntimeAccountingContext(context())
    }
}
