import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing
import VaultKit
@testable import AriaMCP

@Suite("ARIA v2 direct data-mobility lower bindings", .scratchDirectory)
struct AriaV2DataMobilityDirectTests {
    @Test("typed selected request executes without argument reconstruction")
    func typedRequestRendersDirectOutcome() async throws {
        let result = try await AriaV2DataMobility(authority: ReindexReceiptAuthority()).execute(
            .reindex(estateID: nil))
        let structured = result.objectValue?["structuredContent"]?.objectValue
        #expect(structured?["tool"] == .string("moot_reindex"))
        #expect(structured?["data"] == .object(["state": .string("already_running")]))
        #expect(structured?["meta"]?.objectValue?["effect"] == .string("write"))
    }

    @Test("vault status snapshots preserve missing and stamped manifest state")
    func vaultStatusSnapshot() throws {
        let vault = ScratchDirectory.active
            .appendingPathComponent("aria-v2-status-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: vault, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: vault) }

        let empty = try VaultTools.statusSnapshot(vaultURL: vault)
        #expect(empty.path == vault.path)
        #expect(empty.manifest == nil)

        try VaultExportManifest.merge([
            "one.md": .init(sha256: "a", drawerID: nil),
            "two.md": .init(sha256: "b", drawerID: nil),
            "three.md": .init(sha256: "c", drawerID: nil),
        ], stampedAt: Date(timeIntervalSince1970: 0), vaultURL: vault)
        let stamped = try VaultTools.statusSnapshot(vaultURL: vault)
        #expect(stamped.manifest?.noteCount == 3)
        #expect(stamped.manifest?.exportedAt == "1970-01-01T00:00:00Z")
    }

    @Test("typed lower refusal preserves its operational reason")
    func lowerRefusalIsNotCollapsed() async throws {
        let result = try await AriaV2DataMobility(authority: RefusingAuthority()).execute(
            tool: "moot_dataset_query",
            arguments: .object(["dataset_id": .string("11111111-1111-4111-8111-111111111111")])
        )
        let error = result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue
        #expect(error?["code"] == .string("mobility_lower_unavailable"))
        #expect(error?["retryable"] == .bool(false))
    }
}

private struct RefusingAuthority: AriaV2DataMobilityAuthority {
    func execute(_ request: AriaV2DataMobilityRequest) async throws -> AriaV2DataMobilityOutcome {
        throw AriaV2DataMobilityLower.unavailable(request.tool)
    }
}

private struct ReindexReceiptAuthority: AriaV2DataMobilityAuthority {
    func execute(_ request: AriaV2DataMobilityRequest) async throws -> AriaV2DataMobilityOutcome {
        guard case .reindex = request else {
            throw AriaV2DataMobilityLower.unavailable(request.tool)
        }
        return .init(
            data: .object(["state": .string("already_running")]),
            compactText: "Reindexing is already running.")
    }
}
