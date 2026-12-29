import AriaMCPWire
import ServingLib

// MARK: - Module note

/// This file declares `AriaV2CallChain`, the ARIA v2 request-processing
/// chain: three ordered hook sequences that wrap a single v2 tool call. Each
/// phase runs from its own extension file (`AriaV2CallChain+Transform`,
/// `+Ingress`, `+Egress`).
///
/// The name "CallChain" is deliberate. "Door" is already taken in this kit:
/// it is the recall-strategy selector on `moot_memory_search` (values: rrf /
/// matrixAware / raw / guess), backed by `DoorManifest` and
/// `provisionDoorConfig`, with its own suite
/// `Tests/AriaMCPTests/DoorDispatchTests.swift`. A second unrelated "Door"
/// in the same module would be read as recall-strategy code.

// MARK: - Call chain

/// The ARIA v2 pre/post processor.
///
/// Build-once and immutable. Validated at construction, then `Sendable`.
/// The three hook chains run in ascending declared-position order; textual
/// registration order has no effect on behaviour.
///
/// **Transform** runs before argument decode. A hook receives the tool name
/// and the raw arguments, may remove keys (so the strict decoder never sees
/// them), and returns the mutated arguments. The transform phase runs before
/// the frozen-mutation guard; it is for argument shape, not for counting.
///
/// **Ingress** (record phase) runs after decode and after the frozen guard,
/// before the handler. A hook receives the tool name and arguments, may
/// mutate them, and may record state for delivery to its own egress hook.
/// Counting happens here so a refused or decode-failed call is not counted.
///
/// **Egress** runs after the handler returns. A hook receives the tool name,
/// the current result, and any state its own ingress hook recorded.
///
/// **Throw policy** (all five rules, no hook error escapes the chain):
/// 1. An egress transform hook that throws: result unchanged, chain continues, failure recorded.
/// 2. A gate hook that throws: chain halts fail-closed. A guard that cannot decide
///    must not be assumed to permit.
/// 3. An ingress hook that throws: arguments unchanged, no state recorded, that
///    concern's egress hook does not run.
/// 4. If the failed-ingress concern has a gate egress hook: chain halts fail-closed
///    at that egress position (rule 2 applied retroactively).
/// 5. A transform hook that throws: arguments unchanged, chain continues, failure recorded.
///
/// **Scope of containment:** Swift `throw` errors are contained. `fatalError` and
/// Objective-C exceptions are not catchable by this component and propagate normally.
///
/// This component does NOT synthesize a refusal payload on a halt. It halts,
/// returns the payload unmodified, and tells the caller why. The caller renders.
public struct AriaV2CallChain: Sendable {

    // Transform hooks sorted by declared position (ascending).
    let transformChain: [(concernName: String, hook: @Sendable (String, JSONValue) async throws -> JSONValue)]
    // Ingress hooks sorted by declared position (ascending).
    let ingressChain: [(concernName: String, hook: @Sendable (String, JSONValue) async throws -> (JSONValue, JSONValue?))]
    // Egress hooks sorted by declared position (ascending).
    let egressChain: [(concernName: String, hook: AriaV2EgressHook)]
    // Names of concerns whose egress hook is a gate (for fail-closed lookup).
    let gatingConcerns: Set<String>

    /// Construct the chain from an ordered list of registrations.
    ///
    /// Validation happens here; `runTransform`, `runIngress`, and `runEgress` never throw.
    ///
    /// - Throws: `AriaV2CallChainError.duplicateConcernName` if two registrations
    ///   share a concern name.
    /// - Throws: `AriaV2CallChainError.duplicateTransformPosition` if two transform
    ///   hooks share a declared position.
    /// - Throws: `AriaV2CallChainError.duplicateIngressPosition` if two ingress
    ///   hooks share a declared position.
    /// - Throws: `AriaV2CallChainError.duplicateEgressPosition` if two egress
    ///   hooks share a declared position.
    public init(registrations: [AriaV2ChainRegistration]) throws {
        // 1. Reject duplicate concern names.
        var seenNames = Set<String>()
        for r in registrations {
            guard seenNames.insert(r.concernName).inserted else {
                throw AriaV2CallChainError.duplicateConcernName(r.concernName)
            }
        }

        // 2. Collect and sort transform hooks; reject duplicate positions.
        var transformEntries: [(pos: Int, name: String, hook: @Sendable (String, JSONValue) async throws -> JSONValue)] = []
        var seenTransformPos = Set<Int>()
        for r in registrations {
            guard let (pos, hook) = r.transform else { continue }
            guard seenTransformPos.insert(pos).inserted else {
                throw AriaV2CallChainError.duplicateTransformPosition(pos)
            }
            transformEntries.append((pos, r.concernName, hook))
        }
        transformEntries.sort { $0.pos < $1.pos }

        // 3. Collect and sort ingress hooks; reject duplicate positions.
        var ingressEntries: [(pos: Int, name: String, hook: @Sendable (String, JSONValue) async throws -> (JSONValue, JSONValue?))] = []
        var seenIngressPos = Set<Int>()
        for r in registrations {
            guard let (pos, hook) = r.ingress else { continue }
            guard seenIngressPos.insert(pos).inserted else {
                throw AriaV2CallChainError.duplicateIngressPosition(pos)
            }
            ingressEntries.append((pos, r.concernName, hook))
        }
        ingressEntries.sort { $0.pos < $1.pos }

        // 4. Collect and sort egress hooks; reject duplicate positions.
        var egressEntries: [(pos: Int, name: String, hook: AriaV2EgressHook)] = []
        var seenEgressPos = Set<Int>()
        var gating = Set<String>()
        for r in registrations {
            guard let (pos, hook) = r.egress else { continue }
            guard seenEgressPos.insert(pos).inserted else {
                throw AriaV2CallChainError.duplicateEgressPosition(pos)
            }
            egressEntries.append((pos, r.concernName, hook))
            if case .gate = hook { gating.insert(r.concernName) }
        }
        egressEntries.sort { $0.pos < $1.pos }

        self.transformChain = transformEntries.map { ($0.name, $0.hook) }
        self.ingressChain = ingressEntries.map { ($0.name, $0.hook) }
        self.egressChain = egressEntries.map { ($0.name, $0.hook) }
        self.gatingConcerns = gating
    }
}
