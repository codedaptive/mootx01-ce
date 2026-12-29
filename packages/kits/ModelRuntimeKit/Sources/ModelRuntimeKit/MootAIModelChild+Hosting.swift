#if os(macOS)
import Foundation

extension MootAIModelChild {
    func childLaunches() -> UInt64 { launches }

    func requestsInFlight() -> Int { inFlight.count }

    func requestsWaitingForSlot() -> Int { waitingForSlot }

    func isRunning() -> Bool { child != nil }

    func unreapedProcessID() -> pid_t? {
        confirmPendingReap()
        return pendingReap?.processID
    }

    func host(_ next: MootAIHosting) {
        guard next != hosting else { return }
        hosting = next
        if child != nil { restartDue = true }
    }

    func health() async -> MootAIHealth? {
        guard child != nil else { return nil }
        guard let response = try? await exchange(model: nil, timeoutSeconds: 30, answersWork: false, { id in
            .init(protocolVersion: MootAIProtocol.version, requestID: id, health: .init())
        }) else { return nil }
        return MootAIHealth(slots: response.slots, loadStates: response.loadState ?? [],
                            residentBytes: memory.residentBytes())
    }
}
#endif
