#if os(macOS)
import Foundation

extension MootAIModelChild {
    func send(_ build: @Sendable (UInt64) -> MootAIProtocol.Request, model: String?, packageID: String?,
              timeoutSeconds: TimeInterval?, answersWork: Bool) async -> Outcome {
        guard let child else { return .died("no child", movedDown: nil) }
        let id = requestIDs.next()
        useGeneration &+= 1
        let unit = model.flatMap { self.unit(of: $0) }
        if let unit { free[unit] = (free[unit] ?? Self.slotsPerChip) - 1 }
        let request = build(id)
        let watchdogSeconds = watchdogSeconds(for: request, timeoutSeconds: timeoutSeconds)
        let serial = launches
        return await withTaskCancellationHandler {
            await withCheckedContinuation { (continuation: CheckedContinuation<Outcome, Never>) in
                inFlight[id] = InFlight(continuation: continuation, packageID: packageID, unit: unit,
                                        answersWork: answersWork, child: serial, withModel: model != nil)
                child.write(request) { [weak self] error in
                    Task { await self?.childEnded(serial: serial, reason: "write failed: \(error)", pipeEnded: true) }
                }
                guard let watchdogSeconds else { return }
                inFlight[id]?.watchdogSeconds = watchdogSeconds
                inFlight[id]?.watchdog = Task { [weak self] in
                    guard (try? await Task.sleep(for: .milliseconds(Int(min(watchdogSeconds, 86_400 * 2) * 1000)))) != nil
                    else { return }
                    await self?.watchdog(id, serial: serial)
                }
            }
        } onCancel: {
            Task { await self.abandon(id) }
        }
    }

    /// A cancelled caller stops waiting; its request, if the child has it, answers into nothing.
    func abandon(_ id: UInt64) {
        guard let continuation = inFlight[id]?.continuation else { return }
        inFlight[id]?.continuation = nil
        continuation.resume(returning: .cancelled)
    }

    func watchdogTimeouts() -> [TimeInterval?] {
        inFlight.sorted { $0.key < $1.key }.map(\.value.watchdogSeconds)
    }

    func watchdog(_ id: UInt64, serial: UInt64) {
        guard let entry = inFlight[id], entry.child == serial else { return }
        inFlight[id] = nil
        entry.continuation?.resume(returning: .timedOut)
        childEnded(serial: serial, reason: "request \(id) outlived its watchdog", pipeEnded: false)
    }

    func received(_ response: MootAIProtocol.Response, serial: UInt64) {
        guard serial == launches, let child else { return }
        guard response.protocolVersion == MootAIProtocol.version else {
            childEnded(serial: serial, reason: "protocol \(response.protocolVersion), not "
                       + "\(MootAIProtocol.version): \(response.error ?? "no error given")",
                       pipeEnded: false, protocolFault: true)
            return
        }
        guard let entry = inFlight.removeValue(forKey: response.requestID) else {
            childEnded(serial: serial, reason: "answered request \(response.requestID), which is not in flight",
                       pipeEnded: false, protocolFault: true)
            return
        }
        for placement in response.placements ?? [] {
            ModelPlacements.shared.record(placement, startUnit: requestedUnit)
        }
        if let slots = response.slots {
            free = [.neuralEngine: slots.neuralEngine, .gpu: slots.gpu, .cpu: slots.cpu]
        } else if let unit = entry.unit {
            free[unit] = (free[unit] ?? 0) + 1
        }
        for status in response.loadState ?? [] { states[status.model] = status }
        entry.watchdog?.cancel()
        child.answers += 1
        if entry.answersWork, response.error == nil { deathsInARow = 0 }
        if child.answers >= limits.maximumRequests { restartDue = true }
        entry.continuation?.resume(returning: .answered(response))
        wake()
        if inFlight.isEmpty { scheduleIdleReap() }
    }
}
#endif
