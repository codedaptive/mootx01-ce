#if os(macOS)
import Foundation

extension MootAIModelChild {
    func exchange(model: String?, packageID: String? = nil, timeoutSeconds: TimeInterval, answersWork: Bool,
                  _ build: @Sendable (UInt64) -> MootAIProtocol.Request) async throws -> MootAIProtocol.Response {
        try await served(model: model, packageID: packageID, timeoutSeconds: timeoutSeconds,
                         answersWork: answersWork, build).response
    }

    func served(model: String?, packageID: String? = nil, timeoutSeconds: TimeInterval?, answersWork: Bool,
                check: (MootAIProtocol.Response) throws -> MootAIProtocol.Response = checked,
                _ build: @Sendable (UInt64) -> MootAIProtocol.Request) async throws
        -> (response: MootAIProtocol.Response, serial: UInt64) {
        var deaths = 0
        var restartedFor: Set<String> = []
        while true {
            try Task.checkCancellation()
            try await readyChild()
            if let packageID, !childPackages.contains(packageID) {
                guard packages[packageID] != nil else { throw RuntimeFailure.unsupportedPackage }
                try await ensureLoaded(packageID)
                continue
            }
            if let model, let unit = unit(of: model), (free[unit] ?? Self.slotsPerChip) <= 0, !inFlight.isEmpty {
                waitingForSlot += 1
                defer { waitingForSlot -= 1 }
                await waitForChange()
                continue
            }
            let sentTo = launches
            switch await send(build, model: model, packageID: packageID, timeoutSeconds: timeoutSeconds,
                              answersWork: answersWork) {
            case .answered(let response):
                if response.errorCode == "dead" {
                    childEnded(serial: sentTo, reason: "mootai: \(model ?? self.model) was marked dead in its child",
                               pipeEnded: false)
                    throw MootAIFailure.inferenceFailed(response.error ?? "")
                }
                moveUpIfCompiled(response)
                if try await retries(response, model: model, restartedFor: &restartedFor) { continue }
                return (try check(response), sentTo)
            case .died(let reason, let movedDown):
                let moved = model == nil ? nil : movedDown
                if moved == nil { deaths += 1 }
                try Self.resendAfterDeath(reason, movedDown: moved, deaths: deaths)
            case .protocolFault(let reason):
                throw MootAIFailure.malformedResponse("mootai answered out of protocol: \(reason)")
            case .timedOut:
                throw MootAIFailure.timedOut("mootai request deadline exceeded")
            case .cancelled:
                throw CancellationError()
            }
        }
    }

    /// A response's error as the caller's error; the response itself when it
    /// has none. A named `RuntimeFailure` is thrown as itself (an unknown name
    /// is `malformedResponse`); any other error answer is `answered`, with its
    /// wire code and text, for the caller's kit to map.
    static func checked(_ response: MootAIProtocol.Response) throws -> MootAIProtocol.Response {
        guard let error = response.error else { return response }
        if let name = response.runtimeFailure {
            guard let failure = MootAIProtocol.runtimeFailure(named: name) else {
                throw MootAIFailure.malformedResponse("mootai named an unknown runtime failure")
            }
            throw failure
        }
        throw MootAIFailure.answered(code: response.errorCode, message: error)
    }

    /// `checked` for a classify or generate run of `packageID`. The child's final
    /// `resourceDenied` beside errorCode `waiting` (after any GPU-first restart and
    /// resend) is the engine refusing the model: thrown as `ModelEngineRefusal`, so
    /// the runtime manager drops the backend. A `resourceDenied` with no errorCode
    /// (the child's own admission refusal) is no refusal and stays `resourceDenied`.
    static func checkedRun(packageID: String, _ response: MootAIProtocol.Response) throws
        -> MootAIProtocol.Response {
        if let error = response.error, response.errorCode == "waiting",
           let name = response.runtimeFailure, MootAIProtocol.runtimeFailure(named: name) == .resourceDenied {
            throw ModelEngineRefusal(model: packageID, reason: error)
        }
        return try checked(response)
    }

    func watchdogSeconds(for request: MootAIProtocol.Request, timeoutSeconds: TimeInterval?) -> TimeInterval? {
        let run = request.encode.map { (model: $0.model, predictions: $0.texts.count) }
            ?? request.score.map { (model: $0.model, predictions: $0.passages.count) }
        guard let run else { return timeoutSeconds }
        return unit(of: run.model) == nil ? nil : MootAIChild.modelRunTimeout(predictions: run.predictions)
    }

    /// The chip `model`'s requests run on, from the latest load states; nil
    /// when not yet known (the child places it) or while it is waiting or off.
    func unit(of model: String) -> ModelComputeUnit? {
        guard let status = states[model], status.state == .running || status.state == .runningLower else { return nil }
        return status.unit
    }
}
#endif
