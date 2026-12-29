// UtilityTierTests+Support.swift: result readers and moot_propose_contradictions
// fixtures shared by the utility tier pieces.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@testable import SynapseKit
@testable import AriaMCP
import AriaMCPTestSupport
import ServingLib

extension UtilityTierTests {

    // Pin fixture filing independently of wall-clock dispatch and trace reads.
    static let fixtureCaptureInstant = Date(timeIntervalSince1970: 1_700_000_000)

    func text(of result: JSONValue) -> String {
        guard case let .object(obj) = result,
              case let .array(content)? = obj["content"],
              case let .object(first)? = content.first,
              case let .string(s)? = first["text"]
        else { return "" }
        return s
    }

    func data(of result: JSONValue) -> [String: JSONValue]? {
        result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue
    }

    // MARK: - moot_propose_contradictions through tools/call
    //
    // Entry point: `ToolDispatcher.dispatch(name:arguments:)`, the tools/call entry
    // of the selected v2 surface. Every test runs the real hunt and propose services
    // over a real estate. No envelope is hand-built.
    //
    // Fixture and clock: makeProposeEstate and makeProposeDispatcher come from
    // AriaMCPTestSupport. The dispatcher is pinned through MOOT_BENCH_EPOCH_NOW
    // (BenchClock) at 2023-11-14T22:13:20.999Z. Each dispatch reads one call index, so
    // the hunt is the first read and stamps the base instant. Each later dispatch reads
    // the next whole second. The fixture's direct captures use the fixed capture instant
    // in AriaMCPTestSupport/makeProposeEstate.swift rather than the bench clock.

    /// The complete key set of a created or existing candidate row. A settled row
    /// carries only `status`.
    static let proposalRowKeys: Set<String> = ["status", "tunnel_id", "lifecycle"]

    /// Runs `moot_hunt_contradictions` and returns its analysis reference, its
    /// `expires_at`, and the candidate IDs in hunt order. The fixture must yield at
    /// least two candidates, or the test fails here, at setup.
    func runProposeHunt(_ dispatcher: ToolDispatcher) async throws
        -> (ref: String, expiresAt: String?, candidateIDs: [String], pairs: [Set<String>]) {
        let result = try await dispatcher.dispatch(
            name: "moot_hunt_contradictions", arguments: .object([:]))
        let body = try #require(data(of: result), "hunt must return structuredContent.data")
        let ref = try #require(body["analysis_ref"]?.stringValue, "hunt must return analysis_ref")
        let candidates = try (body["candidates"]?.arrayValue ?? []).map { try #require($0.objectValue) }
        let ids = try candidates.map { try #require($0["candidate_id"]?.stringValue) }
        let pairs = try candidates.map { candidate in
            Set(try ["source", "target"].map {
                try #require(candidate[$0]?.objectValue?["memory_id"]?.stringValue).lowercased()
            })
        }
        try #require(ids.count >= 2,
                     "the three-memory fixture must yield at least two hunt candidates; got \(ids.count)")
        return (ref, body["expires_at"]?.stringValue, ids, pairs)
    }

    /// The `structuredContent.data.candidates` rows, in wire order. Empty when the
    /// field is absent, so the count assertion at each call site names the gap.
    func proposalRows(_ result: JSONValue) -> [[String: JSONValue]] {
        (data(of: result)?["candidates"]?.arrayValue ?? []).compactMap { $0.objectValue }
    }

    /// Validates the whole `structuredContent` of a propose result against the
    /// outputSchema the registry advertises for `moot_propose_contradictions`. The same
    /// source feeds the `moot_list_lenses` gate. The minimal validator checks neither
    /// `const` nor `enum`, so the envelope's const members and the status spellings are
    /// asserted directly.
    func expectProposeEnvelopeConforms(_ result: JSONValue, path: String) throws {
        let registry = AriaV2SelectedCatalog.registry(environment: [:])
        let op = try #require(
            registry.operations.first(where: { $0.publicName == "moot_propose_contradictions" }),
            "moot_propose_contradictions must be in the registry")
        let envelope = try #require(
            result.objectValue?["structuredContent"],
            "\(path): structuredContent must be present")
        validateJSONSchema(envelope, schema: op.projection.outputSchema, path: path)

        #expect(envelope.objectValue?["surface_version"] == .string("v2"), "\(path): surface_version must be v2")
        #expect(envelope.objectValue?["tool"] == .string("moot_propose_contradictions"),
                "\(path): tool must name moot_propose_contradictions")
        let meta = envelope.objectValue?["meta"]?.objectValue
        #expect(meta?["effect"] == .string("write"), "\(path): meta.effect must be write")
        #expect(meta?["completeness"] == .string("incomplete"), "\(path): meta.completeness must be incomplete")
        for row in proposalRows(result) {
            if let status = row["status"]?.stringValue {
                #expect(["created", "existing", "settled"].contains(status),
                        "\(path): status \(status) is not one of the released spellings")
            }
        }
    }

    /// Created and existing rows carry a tunnel and lifecycle; settled rows carry status only.
    func expectRowShape(_ row: [String: JSONValue], path: String) {
        let keys = Set(row.keys)
        let status = row["status"]?.stringValue ?? "(absent)"
        if status == "settled" {
            #expect(keys == ["status"],
                    "\(path): a settled row carries only status; got \(keys.sorted())")
        } else {
            #expect(keys == Self.proposalRowKeys,
                    "\(path): a \(status) row carries the three keys; got \(keys.sorted())")
            expectLowercaseUUID(row["tunnel_id"]?.stringValue, "\(path).tunnel_id")
            #expect(row["lifecycle"] == .string("proposed"), "\(path).lifecycle must be proposed")
        }
    }

    func expectLowercaseUUID(_ value: String?, _ label: String) {
        guard let value, let uuid = UUID(uuidString: value) else {
            Issue.record("\(label) must be a UUID; got \(String(describing: value))")
            return
        }
        #expect(uuid.uuidString.lowercased() == value, "\(label) must be the lowercase canonical form")
    }
}
