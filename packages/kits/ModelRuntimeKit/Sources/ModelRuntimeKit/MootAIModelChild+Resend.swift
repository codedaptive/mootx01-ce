#if os(macOS)
import Foundation
import os

extension MootAIModelChild {
    func retries(_ response: MootAIProtocol.Response, model: String?, restartedFor: inout Set<String>) async throws
        -> Bool {
        if response.errorCode == "noSlot" {
            if !inFlight.isEmpty { await waitForChange() } else { try await Task.sleep(for: .milliseconds(50)) }
            return true
        }
        guard response.errorCode == "waiting", let model,
              let value = response.loadState?.first(where: { $0.model == model })?.gpuFirstValue,
              restartedFor.insert(value).inserted else { return false }
        gpuFirst.insert(value)
        restartDue = true
        MootAIChild.log.notice("mootai: \(model, privacy: .public) is waiting on the Neural Engine; restarting with --gpu-first \(value, privacy: .public)")
        return true
    }

    static func resendAfterDeath(_ reason: String, movedDown: Bool?, deaths: Int) throws {
        switch movedDown {
        case true: return
        case false: throw MootAIFailure.inferenceFailed("mootai child died on its last unit (cpu): \(reason)")
        case nil where deaths >= attempts:
            throw MootAIFailure.inferenceFailed("mootai child died twice on one request: \(reason)")
        case nil: return
        }
    }
}
#endif
