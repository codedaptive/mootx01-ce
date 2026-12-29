import AriaMCPWire
import ServingLib

/// The egress phase of the call chain.
extension AriaV2CallChain {
    /// Run all egress hooks in ascending declared-position order.
    ///
    /// Never throws. Gate errors and fire decisions halt the chain immediately.
    /// Transform errors are contained and the prior result carries forward.
    ///
    /// - Parameters:
    ///   - ingressOutcome: The outcome of the preceding `runIngress` call.
    ///     State from each concern's ingress hook is delivered only to that
    ///     concern's egress hook.
    public func runEgress(
        toolName: String,
        result: JSONValue,
        ingressOutcome: AriaV2IngressOutcome
    ) async -> AriaV2EgressOutcome {
        var current = result
        var failures: [AriaV2HookFailure] = []

        for (name, hook) in egressChain {
            // Rule 3+4: if ingress failed for this concern, apply containment.
            if ingressOutcome.failedConcerns.contains(name) {
                if gatingConcerns.contains(name) {
                    // Rule 4: failed ingress on a gating concern halts fail-closed.
                    return AriaV2EgressOutcome(result: current, halt: .gateFailed(name), failures: failures)
                }
                // Rule 3: non-gating concern — skip its egress hook entirely.
                continue
            }

            let concernState = ingressOutcome.state[name]

            switch hook {
            case .transform(let fn):
                // Rule 1: a transform that throws is contained.
                do {
                    current = try await fn(toolName, current, concernState)
                } catch {
                    failures.append(AriaV2HookFailure(
                        concernName: name,
                        phase: .egress,
                        errorDescription: error.localizedDescription
                    ))
                    // Result unchanged; chain continues.
                }

            case .gate(let fn):
                // Rule 2: a gate that throws halts fail-closed.
                do {
                    switch try await fn(toolName, current, concernState) {
                    case .pass(let newResult):
                        current = newResult
                    case .halt(let haltResult):
                        return AriaV2EgressOutcome(result: haltResult, halt: .gateFired(name), failures: failures)
                    }
                } catch {
                    failures.append(AriaV2HookFailure(
                        concernName: name,
                        phase: .egress,
                        errorDescription: error.localizedDescription
                    ))
                    return AriaV2EgressOutcome(result: current, halt: .gateFailed(name), failures: failures)
                }
            }
        }

        return AriaV2EgressOutcome(result: current, halt: .none, failures: failures)
    }
}
