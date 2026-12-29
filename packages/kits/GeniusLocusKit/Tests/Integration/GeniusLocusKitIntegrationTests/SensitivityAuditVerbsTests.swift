import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
import SubstrateTypes

// The refusals (malformed drawer id, missing durable storage) are in SensitivityAuditVerbsTests+Refusals.swift;
// the estate opener and storage remover are in SensitivityAuditVerbsTestsSupport.swift.

/// out-of-band sensitivity grants (Audit) — the sensitivity-unlock audit seam. Mirrors
/// GRT_AuditEmissionTests' harness (FUP-C's federation-grant audit seam),
/// applied to the five sensitivity-unlock writers. They use four verbs: the
/// denials-suppressed writer reuses sensitivityGrantDenied.
@Suite("Sensitivity-unlock audit emission")
struct SensitivityAuditVerbsTests {

    let now = Date(timeIntervalSince1970: 1_700_000_000)

    @Test
    func recordSensitivityGrantIssuedEmitsExpectedEntry() async throws {
        let (kit, handle) = try await openOneEstate()
        let grantID = UUID()
        let expiresAt = now.addingTimeInterval(30 * 60)
        try await kit.recordSensitivityGrantIssued(handle, tier: .secret, grantID: grantID, expiresAt: expiresAt, now: now)

        let log = try await kit.auditLog(for: handle)
        let entries = log.orderedEntries.filter { $0.verb == .sensitivityGrantIssued }
        #expect(entries.count == 1)
        let entry = try #require(entries.first)
        #expect(entry.rowID == grantID)
        #expect(entry.fieldPath == "secret")
        guard case let .integer(storedExpiry) = entry.afterValue else {
            Issue.record("expected .integer afterValue carrying the expiry epoch-ms"); return
        }
        #expect(storedExpiry == EpochMillis.from(expiresAt),
                "the issued entry must carry its own expiry timestamp (out-of-band sensitivity grants: expiry is passive)")
    }

    @Test
    func recordSensitivityGrantDeniedEmitsExpectedEntry() async throws {
        let (kit, handle) = try await openOneEstate()
        try await kit.recordSensitivityGrantDenied(handle, tier: .restricted, now: now)

        let log = try await kit.auditLog(for: handle)
        let entries = log.orderedEntries.filter { $0.verb == .sensitivityGrantDenied }
        #expect(entries.count == 1)
        #expect(entries.first?.fieldPath == "restricted")
    }

    @Test
    func recordSensitivityGrantRevokedCorrelatesWithIssuedByRowID() async throws {
        let (kit, handle) = try await openOneEstate()
        let grantID = UUID()
        try await kit.recordSensitivityGrantIssued(handle, tier: .restricted, grantID: grantID, expiresAt: now.addingTimeInterval(3600), now: now)
        try await kit.recordSensitivityGrantRevoked(handle, tier: .restricted, grantID: grantID, now: now.addingTimeInterval(60))

        let log = try await kit.auditLog(for: handle)
        let issued = log.orderedEntries.filter { $0.verb == .sensitivityGrantIssued }
        let revoked = log.orderedEntries.filter { $0.verb == .sensitivityGrantRevoked }
        #expect(issued.count == 1 && revoked.count == 1)
        #expect(issued.first?.rowID == revoked.first?.rowID,
                "the revoked entry must correlate with its issued entry by rowID (the shared grant id)")
    }

    @Test
    func denialsSuppressedRowCarriesTheWindowEnd() async throws {
        let nowMs: Int64 = 1_700_000_000_000
        let windowEndsAtMs: Int64 = 1_700_000_300_000
        let fixedNow = Date(timeIntervalSince1970: Double(nowMs) / 1_000)
        let windowEndsAt = Date(timeIntervalSince1970: Double(windowEndsAtMs) / 1_000)
        for (tier, token): (AdjectiveSensitivity, String) in [(.restricted, "restricted"), (.secret, "secret")] {
            let (kit, handle) = try await openOneEstate()
            try await kit.recordSensitivityGrantDenialsSuppressed(handle, tier: tier, windowEndsAt: windowEndsAt, now: fixedNow)
            try await kit.recordSensitivityGrantDenialsSuppressed(handle, tier: tier, windowEndsAt: windowEndsAt, now: fixedNow)
            let suppressed = try await kit.auditLog(for: handle).orderedEntries
            #expect(suppressed.count == 2)
            for entry in suppressed {
                #expect(entry.afterValue == .integer(windowEndsAtMs), "\(token): suppressed denial must carry the integer window end")
            }
            try await kit.recordSensitivityGrantDenied(handle, tier: tier, now: fixedNow)
            let entries = try await kit.auditLog(for: handle).orderedEntries
            #expect(entries.count == 3)
            #expect(Set(entries.map(\.rowID)).count == 3)
            let suppressedIDs = Set(suppressed.map(\.rowID))
            let ordinary = try #require(entries.first { !suppressedIDs.contains($0.rowID) })
            #expect(ordinary.afterValue == .null)
            for entry in entries {
                #expect(entry.verb == .sensitivityGrantDenied)
                #expect(entry.fieldPath == token)
                #expect(entry.beforeValue == .null)
                #expect(entry.tier == .locus)
                #expect(entry.originRowID == nil)
                #expect(entry.hlc.physicalTime >= nowMs)
            }
            #expect(Set(entries.map(\.hlc)).count == 3)
        }
    }

    @Test
    func sensitivityGrantVerbsNeverReuseFederationReservedVerbs() async throws {
        let (kit, handle) = try await openOneEstate()
        try await kit.recordSensitivityGrantIssued(handle, tier: .restricted, grantID: UUID(), expiresAt: now.addingTimeInterval(60), now: now)
        let log = try await kit.auditLog(for: handle)
        #expect(log.orderedEntries.filter { $0.verb == .grantIssued }.isEmpty,
                "sensitivity-unlock must never write the federation-reserved .grantIssued verb")
        #expect(log.orderedEntries.filter { $0.verb == .grantRevoked }.isEmpty)
    }
}
