import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
import SubstrateTypes

// SensitivityAuditVerbsTests: a malformed drawer id refused by read-under-grant, every writer
// failing without durable storage, and every writer refusing a closed handle.

extension SensitivityAuditVerbsTests {

    @Test(arguments: [
        ("not-a-uuid", "drawer id 'not-a-uuid' is not a hyphenated UUID"),
        ("{E621E1F8-C36C-495A-93FC-0C247A3E6E5F}", "drawer id '{E621E1F8-C36C-495A-93FC-0C247A3E6E5F}' is not a hyphenated UUID"),
        ("urn:uuid:E621E1F8-C36C-495A-93FC-0C247A3E6E5F", "drawer id 'urn:uuid:E621E1F8-C36C-495A-93FC-0C247A3E6E5F' is not a hyphenated UUID"),
        ("E621E1F8C36C495A93FC0C247A3E6E5F", "drawer id 'E621E1F8C36C495A93FC0C247A3E6E5F' is not a hyphenated UUID"),
        ("E621E1F8-C36C-495A-93FC-0C247A3E6E5F", nil),
        ("e621e1f8-c36c-495a-93fc-0c247a3e6e5f", nil),
    ] as [(String, String?)])
    func recordSensitivityReadUnderGrantRefusesAMalformedDrawerID(drawerID: String, expectedError: String?) async throws {
        let (kit, handle) = try await openOneEstate()
        do {
            try await kit.recordSensitivityReadUnderGrant(handle, tier: .secret, drawerID: drawerID, now: now)
            #expect(expectedError == nil, "expected malformed drawer error for \(drawerID)")
        } catch {
            #expect("\(error)" == expectedError)
        }
        let entries = try await kit.auditLog(for: handle).orderedEntries.filter { $0.verb == .sensitivityReadUnderGrant }
        if expectedError == nil {
            #expect(entries.count == 1)
            #expect(entries.first?.rowID == UUID(uuidString: "E621E1F8-C36C-495A-93FC-0C247A3E6E5F"))
            #expect(entries.first?.fieldPath == "secret")
        } else {
            #expect(entries.isEmpty)
        }
    }

    @Test
    func sensitivityAuditWriterFailsWithoutDurableStorage() async throws {
        let (kit, handle) = try await openOneEstate()
        await kit.removeSensitivityAuditTestStorage(handle)
        let grantID = UUID()
        let drawerID = UUID().uuidString
        for writer in ["issued", "denied", "revoked", "read-under-grant", "denials-suppressed"] {
            do {
                switch writer {
                case "issued":
                    try await kit.recordSensitivityGrantIssued(handle, tier: .secret, grantID: grantID, expiresAt: now.addingTimeInterval(300), now: now)
                case "denied":
                    try await kit.recordSensitivityGrantDenied(handle, tier: .restricted, now: now)
                case "revoked":
                    try await kit.recordSensitivityGrantRevoked(handle, tier: .secret, grantID: grantID, now: now)
                case "read-under-grant":
                    try await kit.recordSensitivityReadUnderGrant(handle, tier: .secret, drawerID: drawerID, now: now)
                default:
                    try await kit.recordSensitivityGrantDenialsSuppressed(handle, tier: .restricted, windowEndsAt: now.addingTimeInterval(300), now: now)
                }
                Issue.record("\(writer): expected underlyingEstateFailure for missing durable storage")
            } catch GeniusLocusKitError.underlyingEstateFailure(let reason) {
                #expect(reason == "no durable storage for the sensitivity audit row", "\(writer): exact missing-storage reason")
            } catch {
                Issue.record("\(writer): expected underlyingEstateFailure, got \(error)")
            }
        }
        do {
            try await kit.recordSensitivityReadUnderGrant(handle, tier: .secret, drawerID: "not-a-uuid", now: now)
            Issue.record("expected malformed drawer error before the durable append")
        } catch {
            #expect("\(error)" == "drawer id 'not-a-uuid' is not a hyphenated UUID")
        }
    }

    // A closed handle is refused by the registry check (INTERFACE: estateNotOpen
    // for a stale handle), never by the missing-storage refusal.
    @Test(arguments: ["issued", "denied", "revoked", "read-under-grant", "denials-suppressed"])
    func sensitivityAuditWriterRefusesAClosedHandle(writer: String) async throws {
        let (kit, handle) = try await openOneEstate()
        try await kit.close(handle)
        let grantID = UUID()
        await #expect(throws: GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)) {
            switch writer {
            case "issued":
                try await kit.recordSensitivityGrantIssued(handle, tier: .secret, grantID: grantID, expiresAt: now.addingTimeInterval(300), now: now)
            case "denied":
                try await kit.recordSensitivityGrantDenied(handle, tier: .restricted, now: now)
            case "revoked":
                try await kit.recordSensitivityGrantRevoked(handle, tier: .secret, grantID: grantID, now: now)
            case "read-under-grant":
                try await kit.recordSensitivityReadUnderGrant(handle, tier: .secret, drawerID: UUID().uuidString, now: now)
            default:
                try await kit.recordSensitivityGrantDenialsSuppressed(handle, tier: .restricted, windowEndsAt: now.addingTimeInterval(300), now: now)
            }
        }
    }

}
