// DreamAssociatesDispatchTests+ModeValues.swift: an unknown associates value is refused before any sweep, and uppercase
// OFF and RECENT are accepted (Tests 6, 7 and 9).

import Testing
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import CorpusKit
import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

extension DreamAssociatesDispatchTests {
    // MARK: - Test 6 — associates unknown value is refused before any sweep runs

    /// When an unknown value (e.g. "banana") is passed for `associates`, the
    /// operation is refused with a -32602 invalid-argument error thrown from
    /// argument decoding — the lower engine is never reached and no association
    /// sweep runs.
    ///
    /// The topology-change signature (audit,tunnel,kgfact) must be identical
    /// before and after the refused call, proving no tunnel writes occurred.
    ///
    /// Mutation gate: removing the enum guard in AriaV2Dream.Request.init lets
    /// "banana" reach the execution branch, where it falls through to the
    /// default 50-probe cadence and runs an association sweep — the tunnel
    /// count advances and the signature changes, failing the assertion.
    @Test
    func dreamAssociatesRejectsUnknownValue() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "dream-assoc-banana-test")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_700_000_000))
        let handle = try await kit.open(
            storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Date(timeIntervalSince1970: 1_700_000_000))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        defer { Task { try? await kit.close(handle) } }

        // Capture topology signature (audit,tunnel,kgfact) before the refused call.
        let signatureBefore = try await kit.topologyChangeSignature(for: handle)

        // "banana" is not a valid associates value — must throw a JSON-RPC
        // invalid-argument error before the lower engine is reached.
        var caughtError: JSONRPCError?
        do {
            try await dispatcher.dispatch(
                name: "moot_dream",
                arguments: .object([
                    "now": .string("2026-06-11T00:00:00Z"),
                    "associates": .string("banana"),
                ]))
            Issue.record("associates='banana' must throw JSONRPCError but did not throw")
        } catch let e as JSONRPCError {
            caughtError = e
        } catch {
            Issue.record("associates='banana' must throw JSONRPCError, not \(type(of: error)): \(error)")
        }
        #expect(caughtError != nil, "associates='banana' must throw JSONRPCError")

        // Parity gate: allowed list must be sorted alphabetically and match Rust's emission.
        // Both ports sort, so order is part of the contract.
        let allowedValues = caughtError?.data?.objectValue?["allowed"]?.arrayValue?
            .compactMap { $0.stringValue }
        #expect(allowedValues == ["all", "off", "recent"],
                "error data.allowed must be [\"all\", \"off\", \"recent\"] (sorted); got \(String(describing: allowedValues))")

        // Topology signature must be unchanged — no sweep ran.
        let signatureAfter = try await kit.topologyChangeSignature(for: handle)
        #expect(signatureBefore == signatureAfter,
                "topology must not change when associates is refused; before=\(signatureBefore) after=\(signatureAfter)")
    }

    // MARK: - Test 7 — uppercase OFF is accepted and normalised

    /// Uppercase "OFF" is accepted for `associates` and behaves identically to
    /// lowercase "off" — the association sweep step is skipped.
    ///
    /// The `.lowercased()` normalisation in AriaV2Dream.Request.init runs before
    /// the enum check, so "OFF" becomes "off" before validation.
    ///
    /// Mutation gate: moving the `.lowercased()` call to after the enum check
    /// (or removing it) makes "OFF" fail validation with a -32602 throw.
    @Test
    func dreamAssociatesUppercaseOffIsAccepted() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }
        // "OFF" must not throw and must behave as "off" — no associationsWritten
        // appears in the compact text.
        let result = try await dispatcher.dispatch(
            name: "moot_dream",
            arguments: .object([
                "now": .string("2026-06-11T00:00:00Z"),
                "associates": .string("OFF"),
            ]))
        let obj = result.objectValue ?? [:]
        let isError = obj["isError"] == .bool(true)
        #expect(!isError, "associates='OFF' must be accepted (not refused); result: \(result)")
        // "off" skips the association sweep; associationsWritten must be absent
        // from structuredContent.data, matching the behaviour of lowercase "off".
        let data = obj["structuredContent"]?.objectValue?["data"]?.objectValue ?? [:]
        #expect(data["associationsWritten"] == nil,
                "associates='OFF' must skip the sweep (no associationsWritten); data: \(data)")
    }

    // MARK: - Test 9 — uppercase RECENT is accepted

    /// "RECENT" (uppercase) must be accepted and behave as "recent" — the association
    /// sweep runs at the default probe limit, and `associationsWritten` appears in the
    /// response.
    ///
    /// Mutation gate: moving the `.lowercased()` call to after the enum check, or
    /// removing it, makes "RECENT" fail validation with a -32602 throw — this test
    /// goes red immediately.
    @Test
    func dreamAssociatesUppercaseRecentIsAccepted() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }

        // Seed similar sentences so the sweep writes at least one association.
        try await file("neural pathway activation sequence one alpha", via: dispatcher)
        try await file("neural pathway activation sequence two beta", via: dispatcher)
        try await file("neural pathway activation sequence three gamma", via: dispatcher)

        // "RECENT" must not throw and must behave as "recent" — the sweep runs.
        let result = try await dispatcher.dispatch(
            name: "moot_dream",
            arguments: .object([
                "now": .string("2026-06-11T00:00:00Z"),
                "associates": .string("RECENT"),
            ]))
        let obj = result.objectValue ?? [:]
        let isError = obj["isError"] == .bool(true)
        #expect(!isError, "associates='RECENT' must be accepted (not refused); result: \(result)")
        // "recent" runs the default sweep; associationsWritten must be present.
        let data = obj["structuredContent"]?.objectValue?["data"]?.objectValue ?? [:]
        let written = data["associationsWritten"]?.integerValue
        #expect(written != nil,
                "associates='RECENT' must run the default sweep (associationsWritten present); data: \(data)")
    }
}
