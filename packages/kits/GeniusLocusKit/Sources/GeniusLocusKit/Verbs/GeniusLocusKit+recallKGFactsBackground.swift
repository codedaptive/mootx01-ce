import Foundation
import LocusKit

public extension GeniusLocusKit {
    func recallKGFactsBackground(_ handle: EstateHandle) async throws -> [KGFact] {
        #if DEBUG
        ForegroundGate.kgFactReadProbe?(foregroundGate.isBusy)
        #endif
        let estate = try estate(for: handle)
        try requireMountedForRead(handle)
        return try await estate.allKGFacts()
    }
}
