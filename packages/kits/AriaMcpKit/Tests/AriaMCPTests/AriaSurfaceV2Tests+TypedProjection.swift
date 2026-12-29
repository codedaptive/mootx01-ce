// AriaSurfaceV2Tests+TypedProjection.swift: selected handlers that project through typed lower calls, and provenance-sensitive rows kept out of memory reads.
import Foundation
import CognitionKit
@_spi(Testing) import GeniusLocusKit
import LocusKit
import LoopbackHTTP
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import AriaMCP

// A fixed base lets ranking fixtures give later captures strictly newer filing times.
private let fixtureCaptureInstant = Date(timeIntervalSince1970: 1_700_000_000)

extension AriaSurfaceV2Tests {
    @Test func selectedVaultLifecycleUsesTypedJobCustodyAndFrozenPolicy() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }

        let unknown = try await dispatcher.dispatch(
            name: "moot_vault_job",
            arguments: .object(["job_id": .string(UUID().uuidString)]))
        let unknownStructured = unknown.objectValue?["structuredContent"]?.objectValue
        #expect(unknownStructured?["tool"] == .string("moot_vault_job"))
        #expect(unknownStructured?["error"]?.objectValue?["code"] == .string("mobility_unavailable"))

        let (frozen, frozenKit, frozenHandle) = try await makeDispatcher(frozen: true)
        defer { Task { try? await frozenKit.close(frozenHandle) } }
        let refused = try await frozen.dispatch(
            name: "moot_vault_import",
            arguments: .object(["vaultPath": .string("/tmp/aria-v2-unopened-vault")]))
        #expect(refused.objectValue?["structuredContent"]?.objectValue?["error"]?
            .objectValue?["code"] == .string("estate_frozen"))
    }

    @Test func selectedRecallFamilyUsesDirectTypedProjection() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }
        let names = [
            "moot_recall_precise", "moot_recall_temporal", "moot_recall_connected",
            "moot_recall_shaped", "moot_recall_distilled", "moot_recall_vague",
            "moot_recall_walk",
        ]
        for name in names {
            let result = try await dispatcher.dispatch(
                name: name, arguments: .object(["query": .string("typed recall")]))
            let structured = try #require(result.objectValue?["structuredContent"]?.objectValue)
            #expect(structured["tool"] == .string(name))
            #expect(structured["error"] == nil)
            #expect(structured["data"]?.objectValue?["results"]?.arrayValue != nil)
            #expect(structured["meta"]?.objectValue?["effect"] == .string("read"))
        }
    }

    @Test func selectedDatasetQueryUsesDirectTypedProjection() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }

        let filed = try await dispatcher.dispatch(name: "moot_file_dataset", arguments: .object([
            "name": .string("scores"),
            "location": .string("test"),
            "columns": .array([.object(["name": .string("score"), "type": .string("int")])]),
            "rows": .array([.object(["score": .integer(7)])]),
        ]))
        let filedData = try #require(filed.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        let datasetID = try #require(filedData["dataset_id"]?.stringValue)
        #expect(filed.objectValue?["structuredContent"]?.objectValue?["meta"]?.objectValue?["effect"] == .string("write"))

        let queried = try await dispatcher.dispatch(name: "moot_dataset_query", arguments: .object([
            "dataset_id": .string(datasetID),
            "where": .object(["col": .string("score"), "op": .string("gte"), "val": .integer(7)]),
            "limit": .integer(1),
        ]))
        let queryData = try #require(queried.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        #expect(queryData["dataset_id"] == .string(datasetID))
        #expect(queryData["rows_returned"] == .integer(1))
        #expect(queried.objectValue?["structuredContent"]?.objectValue?["meta"]?.objectValue?["effect"] == .string("read"))
    }

    @Test func selectedLensSliceUsesDirectTypedProjection() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }
        let result = try await dispatcher.dispatch(
            name: "moot_lens_keystones", arguments: .object(["wing": .string("work")]))
        let structured = try #require(result.objectValue?["structuredContent"]?.objectValue)
        #expect(structured["tool"] == .string("moot_lens_keystones"))
        #expect(structured["error"] == nil)
        #expect(structured["data"]?.objectValue?["keystones"]?.arrayValue != nil)
        #expect(structured["meta"]?.objectValue?["effect"] == .string("read"))

        let weather = try await dispatcher.dispatch(
            name: "moot_lens_theme_weather", arguments: .object([:]))
        let weatherData = weather.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue
        #expect(weatherData?["weather"]?.arrayValue != nil)

        let complexity = try await dispatcher.dispatch(
            name: "moot_lens_complexity", arguments: .object(["fieldA": .string("room")]))
        let complexityData = complexity.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue
        if case .double? = complexityData?["result"]?.objectValue?["entropyA"] {
            // Expected typed numeric projection.
        } else {
            Issue.record("expected complexity entropyA to be a double")
        }
    }

    @Test func selectedSynthesisUsesDirectTypedProjection() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }
        for sensitivity in [
            LocusKit.Sensitivity.normal, .elevated, .restricted, .secret,
        ] {
            let label = String(describing: sensitivity).lowercased()
            let suffix = sensitivity == .normal ? String(repeating: "🦀", count: 513) : "\(label)token"
            _ = try await kit.capture(handle, CaptureFrame(
                content: "typed synthesis q29 \(label) \(suffix)",
                channel: .typed,
                room: "q29-synthesis",
                latticeAnchor: .udc("004"),
                addedBy: "aria-v2-tests",
                embeddingModelID: "test-model-v1",
                provenanceSensitivity: sensitivity,
                subject: "q29 \(label)"), now: fixtureCaptureInstant)
        }
        let result = try await dispatcher.dispatch(
            name: "moot_synthesize",
            arguments: .object(["query": .string("typed synthesis q29"), "limit": .integer(10)]))
        let structured = try #require(result.objectValue?["structuredContent"]?.objectValue)
        #expect(structured["tool"] == .string("moot_synthesize"))
        #expect(structured["error"] == nil)
        let data = try #require(structured["data"]?.objectValue)
        let summary = try #require(data["summary"]?.stringValue)
        let rows = try #require(data["results"]?.arrayValue)
        let subjects = Set(rows.compactMap { $0.objectValue?["subject"]?.stringValue })
        #expect(subjects == Set(["q29 normal", "q29 elevated"]))
        #expect(!summary.contains("restrictedtoken"))
        #expect(!summary.contains("secrettoken"))
        for row in rows {
            let object = try #require(row.objectValue)
            // context is wired: every visible row must carry the drawer subject
            // and must not leak sensitive content tokens.
            let context = try #require(
                object["context"]?.stringValue,
                "every visible row must carry a non-null context field")
            #expect(!context.contains("restrictedtoken"))
            #expect(!context.contains("secrettoken"))
            #expect((object["excerpt"]?.stringValue?.unicodeScalars.count ?? 0) <= 512)
            #expect(object["fetch"]?.objectValue?["tool"] == .string("moot_memory_get"))
        }
        #expect(structured["meta"]?.objectValue?["effect"] == .string("read"))
    }

    @Test func selectedSynthesisRanksAnOlderQueryMatchAboveRecentDistractors() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }
        let relevant = try await kit.capture(handle, CaptureFrame(
            content: "Orchard radio calibration uses channel 17 and the amber coupler.",
            channel: .typed,
            room: "q29-query",
            latticeAnchor: .udc("004"),
            addedBy: "aria-v2-tests",
            embeddingModelID: "test-model-v1",
            subject: "orchard radio"), now: fixtureCaptureInstant)
        for index in 0..<3 {
            _ = try await kit.capture(handle, CaptureFrame(
                content: "Recent unrelated distractor \(index).",
                channel: .typed,
                room: "q29-query",
                latticeAnchor: .udc("004"),
                addedBy: "aria-v2-tests",
                embeddingModelID: "test-model-v1",
                subject: "unrelated \(index)"), now: fixtureCaptureInstant.addingTimeInterval(TimeInterval(index + 1)))
        }

        let result = try await dispatcher.dispatch(
            name: "moot_synthesize",
            arguments: .object([
                "query": .string("orchard radio calibration"),
                "limit": .integer(1),
            ]))
        let rows = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["results"]?.arrayValue)
        #expect(rows.count == 1)
        #expect(rows[0].objectValue?["memory_id"] == .string(relevant.id.lowercased()))
    }

    @Test func selectedEstateDiagnosticsUseTypedProviderAndExactReadData() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }
        let ping = try await dispatcher.dispatch(name: "moot_estate_ping", arguments: .object([:]))
        let pingData = ping.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue
        #expect((pingData.map { Set($0.keys) } ?? Set<String>()) == Set(["estate_id", "estate_name", "state", "build_serial"]))
        #expect(pingData?["estate_id"] == .string(handle.estateUUID.uuidString.lowercased()))
        #expect(pingData?["state"] == .string("mounted"))

        let rebuild = try await dispatcher.dispatch(name: "moot_rebuild_status", arguments: .object([:]))
        let rebuildData = rebuild.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue
        #expect(rebuildData == ["state": .string("idle"), "matrix": .object([
            "phase": .string("idle"), "generation": .null, "watermark": .string("0.0.0"),
            "reason": .null, "migration_phase": .string("complete"), "reclaimed_bytes": .integer(0)
        ])])
        #expect(rebuild.objectValue?["structuredContent"]?.objectValue?["meta"]?.objectValue?["effect"] == .string("read"))
    }

    @Test func selectedMemorySearchAndGetExcludeProvenanceSensitiveRows() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }
        var hiddenIDs: [String] = []
        for sensitivity in [
            LocusKit.Sensitivity.normal, .elevated, .restricted, .secret,
        ] {
            let label = String(describing: sensitivity).lowercased()
            let drawer = try await kit.capture(handle, CaptureFrame(
                content: "q23 provenance boundary \(label) common-token",
                channel: .typed,
                room: "q23-provenance",
                latticeAnchor: .udc("004"),
                addedBy: "aria-v2-tests",
                embeddingModelID: "test-model-v1",
                provenanceSensitivity: sensitivity,
                subject: "q23 \(label)"), now: fixtureCaptureInstant)
            if sensitivity == .restricted || sensitivity == .secret {
                hiddenIDs.append(drawer.id)
            }
        }

        let searched = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object(["query": .string("q23 provenance boundary common-token"), "limit": .integer(10)]))
        let rows = try #require(searched.objectValue?["structuredContent"]?.objectValue?["data"]?
            .objectValue?["results"]?.arrayValue)
        let subjects = Set(rows.compactMap { $0.objectValue?["subject"]?.stringValue })
        #expect(subjects.contains("q23 normal"))
        #expect(subjects.contains("q23 elevated"))
        #expect(!subjects.contains("q23 restricted"))
        #expect(!subjects.contains("q23 secret"))

        for memoryID in hiddenIDs {
            let response = try await dispatcher.dispatch(
                name: "moot_memory_get",
                arguments: .object(["memory_id": .string(memoryID)]))
            #expect(response.objectValue?["isError"] == .bool(true))
            #expect(response.objectValue?["structuredContent"]?.objectValue?["error"]?
                .objectValue?["code"] == .string("memory_not_found"))
        }
    }
}
