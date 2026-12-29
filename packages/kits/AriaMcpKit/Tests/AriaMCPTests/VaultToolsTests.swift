// VaultToolsTests.swift
//
// Coverage for the moot_vault_* control surface on ARIA_MCP that needs no
// running background job. Every dispatch case runs against a real in-memory
// GeniusLocusKit estate (no mocks) and a unique vault dir in the test's
// scratch directory. Covers: tool listing, vault gating, argument
// validation, reconcile without a manifest, the legacy-manifest review gate,
// a launch returning its job_id at once, an unknown job id, the job cap
// (atomic registration, release on completion and on a throwing preflight,
// concurrent launches), and component-wise path containment.
//
// The tests that wait for a background export or import job to finish poll
// moot_vault_job on a real clock, so they are in the integration target
// (Tests/Integration/AriaMCPIntegrationTests/VaultToolsJobIntegrationTests.swift).
//
// This file holds tool listing, vault gating and argument validation;
// VaultToolsTests+ReconcileAndLaunch.swift holds reconcile, the legacy-manifest gate,
// job launches and the unknown job id; VaultToolsTests+JobCapAndPaths.swift holds the
// job cap and path containment.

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

/// `.serialized`: every dispatch case opens live in-memory estates and
/// touches the filesystem — same discipline as LensToolsTests.
@Suite("Vault tools", .serialized, .scratchDirectory)
struct VaultToolsTests {

    // MARK: - Projection

    @Test func toolListContainsFiveVaultTools() {
        let names = Set(ToolProjection.tools().map(\.name))
        #expect(names.contains("moot_vault_export"))
        #expect(names.contains("moot_vault_import"))
        #expect(names.contains("moot_vault_status"))
        #expect(names.contains("moot_vault_reconcile"))
        #expect(names.contains("moot_vault_job"))
    }

    /// Vault tools carry `.interface` provenance like every other v2 tool:
    /// `ToolProjection.tools()` takes the whole catalog from
    /// `AriaV2SelectedCatalog.cachedProjectedTools(vaultEnabled:)`, whose
    /// descriptors all come from one shared `descriptor(...)` helper that
    /// defaults provenance to `.interface`. No call site overrides it.
    /// Identity is by name prefix, not a dedicated case.
    @Test func vaultToolsCarryVaultProvenance() {
        let vaultTools = ToolProjection.tools().filter {
            $0.name.hasPrefix("moot_vault_")
        }
        #expect(vaultTools.count == 5)
        for tool in vaultTools {
            #expect(tool.provenance == .interface)
        }
    }

    /// v2 has no populated `.federation` provenance (every descriptor, including
    /// `moot_federated_recall`, defaults to `.interface`), so the sole
    /// federation-purpose tool is identified by its advertised name.
    @Test func vaultToolsDoNotDisturbTheFederationCount() {
        let federationTools = ToolProjection.tools().filter {
            $0.name == "moot_federated_recall"
        }
        #expect(federationTools.count == 1)
    }

    // MARK: - Vault gating

    /// When MOOTX01_VAULT=0 (installed with --vault-off), all five vault tools
    /// and the filesystem-importing palace import tool are absent from the
    /// tools/list surface. Default (env absent or ≠ "0") is vault-on.

    /// Vault is on when MOOTX01_VAULT is absent from the environment.

    /// vaultEnabled(environment:) reads the env var correctly.
    @Test func vaultEnabledReadsEnvVar() {
        #expect(ToolProjection.vaultEnabled(environment: [:]) == true)            // absent = on
        #expect(ToolProjection.vaultEnabled(environment: ["MOOTX01_VAULT": "1"]) == true)
        #expect(ToolProjection.vaultEnabled(environment: ["MOOTX01_VAULT": "0"]) == false)
        // Only the literal "0" disables vault; other values keep it on.
        #expect(ToolProjection.vaultEnabled(environment: ["MOOTX01_VAULT": ""]) == true)
        #expect(ToolProjection.vaultEnabled(environment: ["MOOTX01_VAULT": "off"]) == true)
    }

    /// Vault admission is registry-owned: when vault is off its operations are
    /// absent from the selected-v2 catalog. The pure environment predicate is
    /// unit-tested here; public admission is covered by the selected surface tests.
    @Test func vaultOffToolListIsStableAcrossCallSites() {
        // Both the zero-arg overload (live env) and the env-injected overload
        // produce the same vault-on result in a test process where
        // MOOTX01_VAULT is not set to "0". The env var path is covered above.
        let liveEnv = ProcessInfo.processInfo.environment
        let live = ToolProjection.tools()
        let injected = ToolProjection.tools(environment: liveEnv)
        #expect(live.count == injected.count)
        #expect(live.map(\.name) == injected.map(\.name))
    }

    // MARK: - Argument validation

    @Test func exportWithoutVaultPathIsRejected() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "v-noarg"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        await #expect(throws: JSONRPCError.self) {
            _ = try await dispatcher.dispatch(
                name: "moot_vault_export", arguments: .object([:]))
        }
    }

    @Test func reconcileWithoutVaultPathIsRejected() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "v-noarg2"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        await #expect(throws: JSONRPCError.self) {
            _ = try await dispatcher.dispatch(
                name: "moot_vault_reconcile", arguments: .object([:]))
        }
    }

    @Test func importWithoutVaultPathIsRejected() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "v-noarg3"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        await #expect(throws: JSONRPCError.self) {
            _ = try await dispatcher.dispatch(
                name: "moot_vault_import", arguments: .object([:]))
        }
    }

    @Test func statusWithoutVaultPathIsRejected() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "v-noarg4"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        await #expect(throws: JSONRPCError.self) {
            _ = try await dispatcher.dispatch(
                name: "moot_vault_status", arguments: .object([:]))
        }
    }

    @Test func vaultJobWithoutIDIsRejected() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "v-job-noarg"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        await #expect(throws: JSONRPCError.self) {
            _ = try await dispatcher.dispatch(
                name: "moot_vault_job", arguments: .object([:]))
        }
    }
}
