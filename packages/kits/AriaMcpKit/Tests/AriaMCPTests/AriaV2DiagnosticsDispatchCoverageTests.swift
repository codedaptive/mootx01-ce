// AriaV2DiagnosticsDispatchCoverageTests.swift: the suite, its harness, and the read-path dispatch tests
// (connection map, dataset stats, fact timeline, contradiction hunt, timing report).

import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
import Testing
@testable import AriaMCP

/// Dispatch-path coverage for eight ARIA v2 operations. Each test calls
/// `ToolDispatcher.dispatch(name:arguments:)` — the production dispatcher —
/// rather than the typed service directly.
///
/// Every happy-path test asserts a payload value that would change if the
/// handler were swapped for a stub returning empty success; `isError == false`
/// alone is never the only assertion.
///
/// Migration coverage uses the selected v2 catalog names
/// `moot_migration_run` and `moot_migration_confirm`.
@Suite("ARIA v2 diagnostics and orchestration dispatch coverage", .serialized)
struct AriaV2DiagnosticsDispatchCoverageTests {

    // Pin fixture filing independently of wall-clock dispatch and trace reads.
    let fixtureCaptureInstant = Date(timeIntervalSince1970: 1_700_000_000)

    // MARK: - Harness

    /// Creates a fresh in-memory estate and a live ToolDispatcher backed by it.
    /// Pattern matches FdcReclassifyTests.makeDispatcher (serverIdentity variant).
    func makeDispatcher() async throws -> (ToolDispatcher, GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "diag-dispatch-coverage-tests")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixtureCaptureInstant)
        let handle = try await kit.open(
            storage: storage,
            owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: fixtureCaptureInstant)
        return (ToolDispatcher(kit: kit, handle: handle, serverIdentity: "diag-coverage"), kit, handle)
    }

    /// Extracts the typed data map from a v2 envelope response.
    func data(_ result: JSONValue) -> [String: JSONValue]? {
        result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue
    }

    // MARK: - moot_connection_map

    /// Files two memories and links them, then proves the connection_map handler
    /// returns the edge rather than an empty stub response.
    @Test("moot_connection_map dispatch path returns a populated edge list")
    func connectionMapDispatchYieldsEdges() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }

        // Capture two memories so there is a graph edge to return.
        let a = try await kit.capture(handle, CaptureFrame(
            content: "connection map source node",
            channel: .typed,
            room: "connectivity",
            latticeAnchor: .udc("004"),
            addedBy: "dispatch-coverage",
            embeddingModelID: "test-model-v1",
            subject: "conn-src"), now: fixtureCaptureInstant)
        let b = try await kit.capture(handle, CaptureFrame(
            content: "connection map target node",
            channel: .typed,
            room: "connectivity",
            latticeAnchor: .udc("004"),
            addedBy: "dispatch-coverage",
            embeddingModelID: "test-model-v1",
            subject: "conn-tgt"), now: fixtureCaptureInstant)

        _ = try await dispatcher.dispatch(name: "moot_link_memories", arguments: .object([
            "from_id": .string(a.id),
            "to_id": .string(b.id),
            "relationship": .string("references"),
        ]))

        let result = try await dispatcher.dispatch(name: "moot_connection_map", arguments: .object([
            "memory_id": .string(a.id),
        ]))
        #expect(result.objectValue?["isError"] == .bool(false))
        // A stub returning empty success would have an absent or empty edges list.
        let edges = try #require(data(result)?["edges"]?.arrayValue)
        #expect(!edges.isEmpty)
    }

    // MARK: - moot_dataset_stats

    /// Files a single-column dataset, then proves the stats handler returns the
    /// correct dataset_id and a non-nil stats map.
    @Test("moot_dataset_stats dispatch path returns per-column statistics for a filed dataset")
    func datasetStatsDispatchYieldsStats() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }

        // File a minimal dataset so we have a real dataset_id to query.
        let filed = try await dispatcher.dispatch(name: "moot_file_dataset", arguments: .object([
            "name": .string("coverage-scores"),
            "location": .string("test"),
            "columns": .array([.object(["name": .string("score"), "type": .string("int")])]),
            "rows": .array([.object(["score": .integer(42)])]),
        ]))
        let filedData = try #require(
            filed.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        let datasetID = try #require(filedData["dataset_id"]?.stringValue)

        let result = try await dispatcher.dispatch(name: "moot_dataset_stats", arguments: .object([
            "dataset_id": .string(datasetID),
        ]))
        #expect(result.objectValue?["isError"] == .bool(false))
        // The echoed dataset_id must match what we filed.
        // A stub returning empty success would have no dataset_id in data.
        #expect(data(result)?["dataset_id"] == .string(datasetID))
        #expect(data(result)?["stats"]?.objectValue != nil)
    }

    // MARK: - moot_fact_timeline

    /// Files a fact with a known subject, then proves the timeline handler
    /// returns that exact fact rather than an empty stub response.
    @Test("moot_fact_timeline dispatch path returns facts matching the requested subject")
    func factTimelineDispatchYieldsMatchingFacts() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }

        // File a fact so the timeline is non-empty for this subject.
        _ = try await dispatcher.dispatch(name: "moot_file_fact", arguments: .object([
            "subject": .string("timeline-coverage"),
            "predicate": .string("is"),
            "object": .string("verified"),
        ]))

        let result = try await dispatcher.dispatch(name: "moot_fact_timeline", arguments: .object([
            "subject": .string("timeline-coverage"),
        ]))
        #expect(result.objectValue?["isError"] == .bool(false))
        // A stub returning empty success would have an empty facts list.
        let facts = try #require(data(result)?["facts"]?.arrayValue)
        #expect(!facts.isEmpty)
        // The returned fact must carry the exact subject we filed.
        // Changing "timeline-coverage" here to any other string causes this test to fail,
        // proving the assertion discriminates between real handler output and a stub.
        #expect(facts[0].objectValue?["subject"] == .string("timeline-coverage"))
    }

    // MARK: - moot_hunt_contradictions

    /// Proves the contradiction hunt handler returns an analysis reference for
    /// an empty estate.  An empty-success stub would omit the analysis_ref key.
    @Test("moot_hunt_contradictions dispatch path returns an analysis reference token")
    func huntContradictionsDispatchYieldsAnalysisRef() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }

        // Empty estate: no contradictions, but the handler still returns an
        // estate-specific analysis_ref and an empty candidates array.
        let storeBefore = try await kit.topologyChangeSignature(for: handle)
        let result = try await dispatcher.dispatch(
            name: "moot_hunt_contradictions", arguments: .object([:]))
        #expect(result.objectValue?["isError"] == .bool(false))
        // A stub returning empty success would have no analysis_ref in data.
        let analysisRef = try #require(data(result)?["analysis_ref"]?.stringValue)
        #expect(!analysisRef.isEmpty)
        let storeAfter = try await kit.topologyChangeSignature(for: handle)
        #expect(storeAfter == storeBefore,
                "moot_hunt_contradictions is read-only; store changed from \(storeBefore) to \(storeAfter)")
    }

    // MARK: - moot_timing_report

    /// Proves the timing_report dispatch route is wired and returns all three
    /// required keys.  A fresh empty estate has zero watermark advancement so
    /// since_ms must be zero.
    @Test("moot_timing_report dispatch path returns timing metrics with required keys")
    func timingReportDispatchYieldsTimingData() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }

        let result = try await dispatcher.dispatch(name: "moot_timing_report", arguments: .object([:]))
        #expect(result.objectValue?["isError"] == .bool(false))
        // A stub returning empty success would have an absent or empty data map.
        let d = try #require(data(result))
        #expect(d["since_ms"] != nil)
        #expect(d["watermark_ms"] != nil)
        #expect(d["truncated"] != nil)
        // A fresh empty estate has never advanced its watermark.
        #expect(d["since_ms"] == .integer(0))
    }
}
