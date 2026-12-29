#if os(macOS)
import Foundation
import Synchronization

extension MootAIModelChild {
    nonisolated func addMemoryOwner(_ owner: String) { memory.addOwner(owner) }

    nonisolated func removeMemoryOwner(_ owner: String) { memory.removeOwner(owner) }

    nonisolated func residentBytes(owner: String) -> Int64? { memory.residentBytes(owner: owner) }

    nonisolated func recordClassificationArrival() { classificationArrivals.withLock { $0 &+= 1 } }

    nonisolated func classificationRequestsArrived() -> UInt64 { classificationArrivals.withLock { $0 } }
}
#endif
