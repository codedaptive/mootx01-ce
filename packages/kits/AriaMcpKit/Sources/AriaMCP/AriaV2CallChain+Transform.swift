import AriaMCPWire
import ServingLib

/// The transform phase of the call chain.
extension AriaV2CallChain {
    /// Run all transform hooks in ascending declared-position order.
    ///
    /// Never throws. Errors from hooks are contained and recorded. The transform
    /// phase runs before argument decode; a hook can remove a key the strict
    /// decoder rejects and the decoder never sees it.
    public func runTransform(toolName: String, arguments: JSONValue) async -> AriaV2TransformOutcome {
        var current = arguments
        var failures: [AriaV2HookFailure] = []

        for (name, hook) in transformChain {
            do {
                current = try await hook(toolName, current)
            } catch {
                failures.append(AriaV2HookFailure(
                    concernName: name,
                    phase: .transform,
                    errorDescription: error.localizedDescription
                ))
                // Arguments unchanged; chain continues.
            }
        }

        return AriaV2TransformOutcome(arguments: current, failures: failures)
    }
}
