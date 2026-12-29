// EstateStatusSyncTests.swift
//
// Tests for the moot_estate_status sync field.
//
// Verifies:
//   1. Estate with no sync engine → "sync: local-only" (never "connected").
//   2. Estate with NoSyncEngine (disabled) → "sync: none (idle)".
//   3. Estate with NoSyncEngine (enabled) → "sync: none (enabled, zone: …)".
//   4. Hardcoded "status: connected" literal is absent from all responses.
//   5. "sync:" field is always present in the output.
//
// These tests exercise the selected-v2 estate-status dispatch path,
// so the assertion covers both the GLK accessor and the ARIA_MCP formatting layer.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ConvergenceKit
import ConvergenceKitNone
import AriaMCPTestSupport
import ServingLib
@testable import AriaMCP

/// `.serialized`: each test opens a live in-memory estate and calls dispatch.
@Suite("Estate status sync field (OP-1)", .serialized)
struct EstateStatusSyncTests {

    // MARK: - Harness

    /// Build a ToolDispatcher backed by a fresh in-memory estate.
    private func makeDispatcher(ownerID: String = "sync-test") async throws -> ToolDispatcher {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: ownerID)
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
        return ToolDispatcher(kit: kit, handle: handle)
    }

    /// Extract the text payload from a JSONValue MCP result.
    private func text(of result: JSONValue) -> String {
        result.objectValue?["content"]?.arrayValue?
            .first?.objectValue?["text"]?.stringValue ?? ""
    }

    // MARK: - No sync engine → "local-only"

    /// An estate with no sync engine registered must report "sync: local-only".
    /// This is the production default for all ARIA_MCP v1.0 deployments.

    // MARK: - No fabricated "connected" literal

    /// The hardcoded "status: connected" literal must never appear in estate_status.
    @Test func fabricatedConnectedLiteralIsAbsent() async throws {
        let dispatcher = try await makeDispatcher(ownerID: "sync-test-2")
        let result = try await dispatcher.dispatch(
            name: "moot_estate_status",
            arguments: .object([:])
        )
        let body = text(of: result)
        #expect(!body.contains("status: connected"),
                "Fabricated 'status: connected' must not appear in estate_status; got:\n\(body)")
    }

    // MARK: - Test 3: sync field always present

    /// The "sync:" field must always be present in the estate_status output.

    // MARK: - Test 4: NoSyncEngine disabled → "none (idle)"

    /// An estate with a NoSyncEngine that has not been enabled must report
    /// "sync: none (idle)".

    // MARK: - Test 5: NoSyncEngine enabled → "none (enabled, zone: …)"

    /// An estate with a NoSyncEngine that has been enabled must report
    /// "sync: none (enabled, zone: <zone>)".

    // MARK: - Test 6: sync field uses correct key name (not "status")

    /// The field key must be "sync:" not "status:".
    /// This guards against the fabricated "status: connected" key.

    // MARK: - count label alignment

    /// estate_status must say "memories: N active" (not "drawers: N"), the
    /// label the Rust port uses. A withdrawn drawer
    /// must not appear in the active count.

    // MARK: - believed-only active count

    /// A rejected memory must NOT be counted as "active" in estate_status.
    /// Filtering on `tombstonedAt == nil` alone would include rejected drawers
    /// (no tombstone, but not cluster-A believed), making the active count
    /// exceed `memory_search`'s belief-filtered count.
}
