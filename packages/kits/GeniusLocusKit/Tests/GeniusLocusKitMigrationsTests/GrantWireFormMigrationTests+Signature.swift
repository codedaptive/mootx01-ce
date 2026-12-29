import CryptoKit
import Foundation
@testable import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Testing

// GrantWireFormMigrationTests: a grant signed in a pre-1.17 form verifies after the hop without
// re-signing, and an off-grid deadline fails verification.

extension GrantWireFormMigrationTests {
    @Test("a grant signed in the pre-1.17 Swift form verifies after the hop without re-signing")
    func swiftFormSignatureSurvives() async throws {
        // Issued between milliseconds; `issueGrant` signs the stored millisecond.
        let issuedAt = Grant.storedInstant(Date(timeIntervalSinceReferenceDate: 801_964_800.123_456_7))
        let deadline = Grant.storedInstant(Date(timeIntervalSinceReferenceDate: 802_051_200.987_654_3))
        let id = try #require(UUID(uuidString: "6F1C0F4E-5A3B-4C2D-9E8F-0A1B2C3D4E5F"))
        let grant = Self.grant(scope: .singleRow(id), lifetime: .until(deadline), issuedAt: issuedAt)
        let (verifies, read) = try await verifiesAfterHop(grant, scope: try Self.oldJSON(OldScope.singleRow(id)),
                                                          lifetime: try Self.oldJSON(OldLifetime.until(deadline)))
        #expect(verifies, "a grant signed before the hop verifies after it")
        #expect(read.scope == grant.scope)
        #expect(read.lifetime == grant.lifetime)
    }

    @Test("a grant signed in the pre-1.17 Rust form verifies after the hop without re-signing")
    func rustFormSignatureSurvives() async throws {
        let issuedAt = Grant.storedInstant(Date(timeIntervalSinceReferenceDate: 801_964_800.123_456_7))
        let deadline = Grant.storedInstant(Date(timeIntervalSinceReferenceDate: 802_051_200.987_654_3))
        let grant = Self.grant(scope: .room("study/notes"), lifetime: .until(deadline), issuedAt: issuedAt)
        let (verifies, read) = try await verifiesAfterHop(grant, scope: #"{"type":"room","name":"study/notes"}"#,
                                                          lifetime: Self.oldRustUntil(deadline))
        #expect(verifies, "a grant signed before the hop verifies after it")
        #expect(read.lifetime == grant.lifetime)
    }

    @Test("a deadline off the millisecond grid moves to its millisecond and fails verification")
    func offGridDeadlineFailsVerification() async throws {
        // Only a grant written by hand carries such a deadline; the hop never
        // widens access, so federation refuses it rather than trusting it.
        let deadline = Date(timeIntervalSinceReferenceDate: 802_051_200.987_654_3)
        let grant = Self.grant(scope: .wholeEstate, lifetime: .until(deadline),
                               issuedAt: Grant.storedInstant(Date(timeIntervalSinceReferenceDate: 801_964_800)))
        let (verifies, read) = try await verifiesAfterHop(grant, scope: try Self.oldJSON(OldScope.wholeEstate),
                                                          lifetime: try Self.oldJSON(OldLifetime.until(deadline)))
        #expect(!verifies, "a signature over an instant the store cannot keep must not verify")
        #expect(read.lifetime == .until(Grant.storedInstant(deadline)))
    }
}
