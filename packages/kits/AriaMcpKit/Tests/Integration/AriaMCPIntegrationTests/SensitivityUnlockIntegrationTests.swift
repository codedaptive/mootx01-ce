// SensitivityUnlockIntegrationTests.swift: the suite with its grant, expiry, restart, lock and filter-classifier tests.
// The shared helpers are in +Support; the read-under-grant audit tests are in +AuditEmission.

import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP
@testable import GeniusLocusKit

/// sensitivity unlock — end-to-end integration through the real
/// dispatch path (`moot_memory_search` / `moot_memory_get`), driving the
/// grant ledger directly (the CLI/UnlockAuthority approval surface is a
/// separate, out-of-band channel; these tests exercise the
/// POLICY the ceiling seam enforces once a grant exists, independent of
/// how that grant was approved).
///
/// Covers grant → visible; expiry
/// (midnight / 30 min) → redacted again; restart → locked; tier
/// independence.
@Suite("sensitivity unlock — ceiling seam integration", .serialized)
struct SensitivityUnlockIntegrationTests {

    // MARK: - Grant → visible (moot_memory_search)

    @Test("a restricted drawer is invisible to search without a grant, visible with one")
    func restrictedDrawerGrantMakesItVisibleInSearch() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "unlock-owner")
        let handle = try await openEstate(in: kit, owner: owner)
        defer { Task { try? await kit.close(handle) } }
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        try await seed("unlock-marker-restricted classified briefing", sensitivity: .restricted, in: handle, kit: kit)

        let before = try await dispatcher.dispatch(name: "moot_memory_search", arguments: .object(["query": .string("unlock-marker-restricted")]))
        #expect(text(of: before).contains("found 0 candidate memories"),
                "without a grant the restricted drawer must not appear at all")

        let now = Date()
        await dispatcher.sensitivityUnlockLedger.grantRestricted(now: now, calendar: utcCalendar)

        let after = try await dispatcher.dispatch(name: "moot_memory_search", arguments: .object(["query": .string("unlock-marker-restricted")]))
        #expect(text(of: after).contains("classified briefing"),
                "with a live restricted grant the drawer's content must be visible")
    }

    // MARK: - Grant → visible (moot_memory_get)

    @Test("a restricted drawer is not-found via moot_memory_get without a grant, found with one")
    func restrictedDrawerGrantMakesItFoundByID() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "unlock-owner")
        let handle = try await openEstate(in: kit, owner: owner)
        defer { Task { try? await kit.close(handle) } }
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        let drawer = try await seed("unlock-get-marker restricted content body", sensitivity: .restricted, in: handle, kit: kit)

        // moot_memory_get returns a not-found row as an isError payload whose
        // structured error code is memory_not_found; it does not throw.
        let arguments: JSONValue = .object(["memory_id": .string(drawer.id)])
        let before = try await dispatcher.dispatch(name: "moot_memory_get", arguments: arguments)
        #expect(isError(before), "without a grant, moot_memory_get must report not-found for a restricted drawer")
        #expect(before.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue?["code"]
                == .string("memory_not_found"))

        await dispatcher.sensitivityUnlockLedger.grantRestricted(now: Date(), calendar: utcCalendar)

        let after = try await dispatcher.dispatch(name: "moot_memory_get", arguments: arguments)
        #expect(!isError(after), "with a live restricted grant, moot_memory_get must find the drawer")
        let memory = after.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["memories"]?
            .arrayValue?.first?.objectValue
        #expect(memory?["content"] == .string("unlock-get-marker restricted content body"))
    }

    // MARK: - Secret tier

    @Test("a secret drawer requires the secret grant specifically — a restricted grant alone is not enough")
    func secretDrawerRequiresSecretGrantSpecifically() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "unlock-owner")
        let handle = try await openEstate(in: kit, owner: owner)
        defer { Task { try? await kit.close(handle) } }
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        try await seed("unlock-secret-marker top secret payload", sensitivity: .secret, in: handle, kit: kit)

        await dispatcher.sensitivityUnlockLedger.grantRestricted(now: Date(), calendar: utcCalendar)
        let stillHidden = try await dispatcher.dispatch(name: "moot_memory_search", arguments: .object(["query": .string("unlock-secret-marker")]))
        #expect(text(of: stillHidden).contains("found 0 candidate memories"),
                "a restricted-only grant must not reveal secret-tier content")

        await dispatcher.sensitivityUnlockLedger.grantSecret(now: Date())
        let nowVisible = try await dispatcher.dispatch(name: "moot_memory_search", arguments: .object(["query": .string("unlock-secret-marker")]))
        #expect(text(of: nowVisible).contains("top secret payload"),
                "a live secret grant must reveal secret-tier content")
    }

    // MARK: - Expiry → redacted again

    @Test("expiry of a secret grant makes the drawer invisible again")
    func secretGrantExpiryRedactsAgain() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "unlock-owner")
        let handle = try await openEstate(in: kit, owner: owner)
        defer { Task { try? await kit.close(handle) } }
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        try await seed("unlock-expiry-marker secret content", sensitivity: .secret, in: handle, kit: kit)

        // Grant "in the past" relative to the search call below by granting
        // at an already-past `now`, then searching — the search path reads
        // wall-clock Date() internally, so to prove expiry deterministically
        // we instead verify directly against the ledger's own now-parameterized
        // API, matching the ledger unit tests' style, and cross-check the
        // dispatch-level effect at a live grant vs. a grant we know has expired.
        let grantedAt = Date().addingTimeInterval(-31 * 60) // 31 minutes ago
        await dispatcher.sensitivityUnlockLedger.grantSecret(now: grantedAt)
        #expect(!(await dispatcher.sensitivityUnlockLedger.isSecretGranted(now: Date())),
                "a grant issued 31 minutes ago must have expired under the fixed 30-minute window")

        let result = try await dispatcher.dispatch(name: "moot_memory_search", arguments: .object(["query": .string("unlock-expiry-marker")]))
        #expect(text(of: result).contains("found 0 candidate memories"),
                "an expired secret grant must not reveal secret-tier content")
    }

    // MARK: - Restart → locked

    @Test("a new ToolDispatcher (simulating a daemon restart) starts fully locked")
    func newDispatcherSimulatesRestartLocked() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "unlock-owner")
        let handle = try await openEstate(in: kit, owner: owner)
        defer { Task { try? await kit.close(handle) } }

        let dispatcher1 = ToolDispatcher(kit: kit, handle: handle)
        await dispatcher1.sensitivityUnlockLedger.grantSecret(now: Date())
        #expect(await dispatcher1.sensitivityUnlockLedger.isSecretGranted(now: Date()))

        // A fresh ToolDispatcher construction — exactly what `mootx01 serve`
        // does on daemon restart — carries a brand-new, fully-locked ledger.
        let dispatcher2 = ToolDispatcher(kit: kit, handle: handle)
        #expect(!(await dispatcher2.sensitivityUnlockLedger.isSecretGranted(now: Date())),
                "a fresh dispatcher (simulating restart) must never inherit a prior grant")
    }

    // MARK: - `lock` drops visibility immediately

    @Test("locking mid-session immediately re-hides granted content")
    func lockingMidSessionReHidesContent() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "unlock-owner")
        let handle = try await openEstate(in: kit, owner: owner)
        defer { Task { try? await kit.close(handle) } }
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        try await seed("unlock-lock-marker sensitive detail", sensitivity: .restricted, in: handle, kit: kit)
        await dispatcher.sensitivityUnlockLedger.grantRestricted(now: Date(), calendar: utcCalendar)
        let visible = try await dispatcher.dispatch(name: "moot_memory_search", arguments: .object(["query": .string("unlock-lock-marker")]))
        #expect(text(of: visible).contains("sensitive detail"))

        await dispatcher.sensitivityUnlockLedger.lock()
        let hiddenAgain = try await dispatcher.dispatch(name: "moot_memory_search", arguments: .object(["query": .string("unlock-lock-marker")]))
        #expect(text(of: hiddenAgain).contains("found 0 candidate memories"))
    }

    // MARK: - isSensitivityFilter classifier (the grant-injection suppression check)

    /// Direct unit coverage of `ToolDispatcher.isSensitivityFilter`, the
    /// classifier that decides whether the grant ceiling should be
    /// injected at all. NOTE: today's `filter` decode
    /// (`AriaV2MemorySearchRequest`) only accepts a small closed vocabulary
    /// ("unconfirmed", "userConfirmed", "exportable", "contained", "pinned")
    /// for the `filter` MCP argument — none of
    /// which produce a `.sensitivity`/`.sensitivityAtMost` case, so this
    /// suppression path is not reachable through the current tool surface.
    /// It is still real, defensive code (protects a future filter-argument
    /// extension from getting silently AND-ed against a grant ceiling) —
    /// this test exercises the classifier directly rather than through a
    /// currently-nonexistent MCP argument shape.
    @Test("isSensitivityFilter recognizes direct, nested, and negated sensitivity constraints")
    func isSensitivityFilterClassifier() {
        #expect(ToolDispatcher.isSensitivityFilter(.sensitivity(.normal)))
        #expect(ToolDispatcher.isSensitivityFilter(.sensitivityAtMost(.elevated)))
        #expect(ToolDispatcher.isSensitivityFilter(.all([.currentlyBelieve, .sensitivityAtMost(.restricted)])))
        #expect(ToolDispatcher.isSensitivityFilter(.any([.exportable, .sensitivity(.secret)])))
        #expect(ToolDispatcher.isSensitivityFilter(.not(.sensitivityAtMost(.normal))))
        #expect(!ToolDispatcher.isSensitivityFilter(.currentlyBelieve))
        #expect(!ToolDispatcher.isSensitivityFilter(.trustworthy))
        #expect(!ToolDispatcher.isSensitivityFilter(.all([.currentlyBelieve, .trustworthy])))
    }
}
