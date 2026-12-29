// VaultToolsTests+Support.swift: the vault job suite's shared helpers: reconcile arguments, a launch's job id, and an
// export awaited to completion.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import VaultKit
import AriaMCPTestSupport
import ServingLib
@testable import AriaMCP

extension VaultToolsTests {
    /// Build an args object with a mix of string and bool values for reconcile.
    func reconcileArgs(vaultPath: String, apply: Bool? = nil) -> JSONValue {
        var dict: [String: JSONValue] = ["vaultPath": .string(vaultPath)]
        if let apply { dict["apply"] = .bool(apply) }
        return .object(dict)
    }

    // MARK: - Async job helpers

    /// Extract the `job_id` from a v2 `moot_vault_import`/`moot_vault_export`
    /// launch result's `structuredContent.data.job_id` field (`launchOutcome`
    /// in Sources/AriaMCP/AriaV2VaultLifecycleAuthority.swift). Throws via `#require` if
    /// the field is absent so failing tests surface a clear error rather
    /// than a confusing nil-unwrap.
    func extractJobID(from result: JSONValue) throws -> String {
        let data = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        return try #require(data["job_id"]?.stringValue)
    }

    /// Export the vault via `moot_vault_export` and wait until the async
    /// job completes. Returns the final job data. Used by reconcile tests
    /// that must read the manifest before proceeding — the manifest is
    /// written inside the background Task, so the export call alone does
    /// not guarantee its existence.
    func runExportAndAwait(
        vault: URL, via dispatcher: ToolDispatcher, scope: String = "believed"
    ) async throws -> [String: JSONValue] {
        // The default export scope is `.exportable` (only
        // exportable-marked rows). These reconcile fixtures are ordinary
        // believed-tier notes, so the setup export uses the explicit `.believed`
        // scope to populate the vault with full fidelity (the round-trip /
        // reconcile behavior these tests exercise is scope-independent).
        let result = try await dispatcher.dispatch(
            name: "moot_vault_export", arguments: vaultArgs(["vaultPath": vault.path, "scope": scope]))
        let jobID = try extractJobID(from: result)
        let data = try await waitForJob(id: jobID, via: dispatcher)
        #expect(data["status"] == .string("complete"), "Export job did not complete within 10 s")
        return data
    }
}
