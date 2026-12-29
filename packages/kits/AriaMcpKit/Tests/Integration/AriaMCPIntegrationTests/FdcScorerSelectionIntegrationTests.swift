import AriaMCPTestSupport
import Foundation
import GeniusLocusKit
import LocusKit
import ServingLib
import Testing
@testable import AriaMCP

@Suite("FDC scorer selections")
struct FdcScorerSelectionIntegrationTests {
    @Test(arguments: ["scorer_dry_run_selections", "scorer_dry_run_limit"])
    func scorerDryRunRefusesInvalidRequests(_ label: String) async throws {
        try await assertScorerRefusal(label)
    }

    @Test(arguments: ["scorer_apply_empty", "scorer_apply_26", "scorer_apply_hidden"])
    func scorerApplyRefusesInvalidSelections(_ label: String) async throws {
        try await assertScorerRefusal(label)
    }

    private func assertScorerRefusal(_ label: String) async throws {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .appendingPathComponent("../../Conformance/aria_v2_refusal_meta_parity.json")
        let rows = try #require(JSONValue.parse(Data(contentsOf: url)).objectValue?["scorer_cases"]?.arrayValue)
        let row = try #require(rows.first { $0.objectValue?["label"] == .string(label) }?.objectValue)
        var arguments = try #require(row["arguments"]?.objectValue)
        let selections = arguments["selections"]?.arrayValue ?? []
        let kit = GeniusLocusKit()
        let handle = try await openToolsTestEstate(in: kit, owner: OwnerCredentials(ownerIdentifier: "scorer-refusal-\(UUID())"))
        defer { Task { try? await kit.close(handle) } }
        var bound: [JSONValue] = []
        for selection in selections {
            var fields = try #require(selection.objectValue)
            let source = try #require(fields["source_id"]?.stringValue)
            let drawer = try await kit.capture(handle, CaptureFrame(
                content: "scorer selection \(source)", channel: .typed, room: "scorer-refusal",
                latticeAnchor: .udc("004"), addedBy: "test", embeddingModelID: "test",
                sensitivity: source == "$hidden" ? .secret : .normal, subject: "scorer \(source)"), now: Date())
            fields["source_id"] = .string(drawer.id)
            bound.append(.object(fields))
        }
        if arguments["selections"] != nil { arguments["selections"] = .array(bound) }
        let before = try await kit.allDrawers(in: handle).sorted { $0.id < $1.id }
        let dispatcher = ToolDispatcher(kit: kit, handle: handle, serverIdentity: "scorer-test")
        let expected = try #require(row["error"]?.objectValue)
        do {
            let result = try await dispatcher.dispatch(name: "moot_reclassify_fdc", arguments: .object(arguments))
            if expected["code"]?.integerValue != nil {
                Issue.record("\(label): expected JSON-RPC decode refusal, got \(result)")
            } else {
                #expect(result.objectValue?["isError"] == .bool(true), "\(label): \(result)")
                #expect(result.objectValue?["structuredContent"]?.objectValue?["error"] == row["error"], "\(label): \(result)")
            }
        } catch let error as JSONRPCError {
            if let code = expected["code"]?.integerValue {
                #expect(Int64(error.code) == code, "\(label)")
                #expect(.string(error.message) == expected["message"], "\(label)")
            } else {
                Issue.record("\(label): expected tool refusal envelope, got \(error)")
            }
        }
        let after = try await kit.allDrawers(in: handle).sorted { $0.id < $1.id }
        #expect(after == before, "\(label): refused selections must not change any drawer")
    }

    /// Pins the opaque mobility refusal for scorer calls on a closed estate.
    @Test(arguments: [false, true])
    func scorerOnAStaleHandleIsMobilityUnavailable(_ apply: Bool) async throws {
        let kit = GeniusLocusKit()
        let handle = try await openToolsTestEstate(in: kit, owner: OwnerCredentials(ownerIdentifier: "scorer-stale-\(UUID())"))
        let captured = try await kit.capture(handle, CaptureFrame(
            content: "stale scorer selection", channel: .typed, room: "scorer-selection",
            latticeAnchor: .udc("004"), addedBy: "test", embeddingModelID: "test",
            subject: "scorer stale"), now: Date())
        let dispatcher = ToolDispatcher(kit: kit, handle: handle, serverIdentity: "scorer-test")
        try await kit.close(handle)

        var arguments: [String: JSONValue] = ["mode": .string("scorer")]
        if apply {
            arguments["apply"] = .bool(true)
            arguments["selections"] = .array([.object([
                "source_id": .string(captured.id),
                "result_id": .string("r370-result-9c1e"),
                "source_revision_digest": .string("r370-digest-4b7d"),
            ])])
        }
        let result = try await dispatcher.dispatch(name: "moot_reclassify_fdc", arguments: .object(arguments))
        let error = result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue
        #expect(result.objectValue?["isError"] == .bool(true))
        #expect(error?["code"] == .string("mobility_unavailable"))
        #expect(error?["message"] == .string("The requested data-mobility operation is unavailable in the selected estate."))
        #expect(error?["retryable"] == .bool(false))
    }

    @Test func scorerApplyRejectsDuplicateSourceSelections() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openToolsTestEstate(in: kit, owner: OwnerCredentials(ownerIdentifier: "scorer-duplicate"))
        defer { Task { try? await kit.close(handle) } }
        let captured = try await kit.capture(handle, CaptureFrame(
            content: "duplicate scorer selection", channel: .typed, room: "scorer-selection",
            latticeAnchor: .udc("004"), addedBy: "test", embeddingModelID: "test",
            subject: "scorer duplicate"), now: Date())
        let before = try #require(try await kit.drawerById(in: handle, rowID: captured.id))
        let selections: [JSONValue] = ["r370-result-9c1e", "r370-result-9c1f"].map { resultID in
            .object([
                "source_id": .string(captured.id), "result_id": .string(resultID),
                "source_revision_digest": .string("r370-digest-4b7d"),
            ])
        }
        let dispatcher = ToolDispatcher(kit: kit, handle: handle, serverIdentity: "scorer-test")
        let result = try await dispatcher.dispatch(name: "moot_reclassify_fdc", arguments: .object([
            "mode": .string("scorer"), "apply": .bool(true), "selections": .array(selections),
        ]))
        let error = result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue
        #expect(result.objectValue?["isError"] == .bool(true), "\(result)")
        #expect(error?["code"] == .string("invalid_scored_selection"))
        #expect(error?["retryable"] == .bool(false))
        #expect(error?["message"] == .string("Apply may select each source once; a source was named under two results."))
        let after = try #require(try await kit.drawerById(in: handle, rowID: captured.id))
        #expect(after == before)
    }
}
