import AriaMCPWire
import ServingLib

/// The ingress (record) phase of the call chain.
extension AriaV2CallChain {
    /// Run all ingress hooks in ascending declared-position order.
    ///
    /// Never throws. Errors from hooks are contained and recorded. The ingress
    /// phase runs after decode and after the frozen guard; counting happens here
    /// so a refused or decode-failed call is not counted.
    public func runIngress(toolName: String, arguments: JSONValue) async -> AriaV2IngressOutcome {
        var current = arguments
        var state: [String: JSONValue] = [:]
        var failedConcerns = Set<String>()
        var failures: [AriaV2HookFailure] = []

        for (name, hook) in ingressChain {
            do {
                let (newArgs, newState) = try await hook(toolName, current)
                current = newArgs
                if let s = newState { state[name] = s }
            } catch {
                failedConcerns.insert(name)
                failures.append(AriaV2HookFailure(
                    concernName: name,
                    phase: .ingress,
                    errorDescription: error.localizedDescription
                ))
                // Arguments unchanged; no state recorded for this concern.
            }
        }

        return AriaV2IngressOutcome(
            arguments: current,
            state: state,
            failedConcerns: failedConcerns,
            failures: failures
        )
    }
}
