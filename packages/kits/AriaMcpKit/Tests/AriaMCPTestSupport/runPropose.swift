import AriaMCPWire
import ServingLib
@testable import AriaMCP

/// Runs `moot_propose_contradictions` with the reference and the selection, in the
/// order given.
package func runPropose(
    _ dispatcher: ToolDispatcher, analysisRef: String, candidateIDs: [String]
) async throws -> JSONValue {
    try await dispatcher.dispatch(name: "moot_propose_contradictions", arguments: .object([
        "analysis_ref": .string(analysisRef),
        "candidate_ids": .array(candidateIDs.map { JSONValue.string($0) }),
    ]))
}
