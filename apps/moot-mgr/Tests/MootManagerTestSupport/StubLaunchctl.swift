@testable import MootManager

actor StubLaunchctl: LaunchctlRunning {
    private var calls: [[String]] = []
    private var outcomes: [String: LaunchctlOutcome] = [:]
    private var heldVerb: String?
    private var held: CheckedContinuation<Void, Never>?
    private var observers: [CheckedContinuation<Void, Never>] = []

    func set(_ verb: String, outcome: LaunchctlOutcome) { outcomes[verb] = outcome }
    func hold(_ verb: String) { heldVerb = verb }
    func recorded() -> [[String]] { calls }

    func waitUntilHeld() async {
        if held != nil { return }
        await withCheckedContinuation { observers.append($0) }
    }

    func release() {
        heldVerb = nil
        held?.resume()
        held = nil
    }

    func run(_ arguments: [String]) async -> LaunchctlOutcome {
        calls.append(arguments)
        let verb = arguments.first ?? ""
        if verb == heldVerb {
            await withCheckedContinuation { continuation in
                held = continuation
                for observer in observers { observer.resume() }
                observers.removeAll()
            }
        }
        return outcomes[verb] ?? .exited(status: 0, output: "")
    }
}
