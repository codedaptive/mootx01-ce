#if os(macOS) && canImport(CoreAI)
import ModelRuntimeKit
import Synchronization

final class CoreAITinyLoadClaim: Sendable {
    static let process = CoreAITinyLoadClaim()
    private let claimed = Mutex(false)

    init() {}

    func claim() throws {
        try claimed.withLock { taken in
            guard !taken else { throw RuntimeFailure.resourceDenied }
            taken = true
        }
    }

    func release() {
        claimed.withLock { $0 = false }
    }
}
#endif
