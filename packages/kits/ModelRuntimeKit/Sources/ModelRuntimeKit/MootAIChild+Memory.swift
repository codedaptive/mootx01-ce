#if os(macOS)
import Foundation

extension MootAIChild {
    public nonisolated func addMemoryOwner(_ owner: String) { modelChild(creating: owner).addMemoryOwner(owner) }

    public nonisolated func removeMemoryOwner(_ owner: String) { modelChild(owner)?.removeMemoryOwner(owner) }

    public nonisolated func residentBytes(owner: String) -> Int64? { modelChild(owner)?.residentBytes(owner: owner) }
}
#endif
