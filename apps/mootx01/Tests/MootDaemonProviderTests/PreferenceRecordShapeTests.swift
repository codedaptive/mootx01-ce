import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider

// MARK: - Preference record and store tests
//
// Covers the preference policy:
//   exact five-field record shape

// MARK: - Record shape

@Suite("ProviderPreference P1 record shape")
struct PreferenceRecordShapeTests {

    @Test("record encodes exactly the five P1 fields — no more, no less")
    func exactFieldSet() throws {
        let pref = makePreference()
        let data = pref.encoded()
        guard let object = try? JSONSerialization.jsonObject(with: data) as? [String: Any] else {
            Issue.record("encoded() produced invalid JSON")
            return
        }
        // Exact key set (5 fields + the MAC = 8 JSON keys).
        let expected: Set<String> = [
            "preferredKind", "preferenceGeneration", "issuedAt",
            "lastCompletedHandoverGeneration",
            "issuingTeamIdentifier", "issuingBundleIdentifier", "issuingSigningClass",
            "preferenceMAC",
        ]
        #expect(Set(object.keys) == expected, "unexpected keys: \(Set(object.keys).symmetricDifference(expected))")
    }

    @Test("generation fields encode as decimal strings, not JSON numbers")
    func integerFieldsAreDecimalStrings() throws {
        let pref = makePreference(generation: 999, issuedAt: 1_700_000_000, lastHandover: 42)
        let data = pref.encoded()
        guard let object = try? JSONSerialization.jsonObject(with: data) as? [String: Any] else {
            Issue.record("invalid JSON"); return
        }
        #expect(object["preferenceGeneration"] as? String == "999")
        #expect(object["issuedAt"] as? String == "1700000000")
        #expect(object["lastCompletedHandoverGeneration"] as? String == "42")
    }

    @Test("round-trip encode/decode preserves all five fields")
    func roundTrip() {
        let original = makePreference(kind: .bundled, generation: 7, issuedAt: 9_000_000, lastHandover: 3)
        let data = original.encoded()
        guard let decoded = ProviderPreference.decode(data) else {
            Issue.record("decode returned nil for valid record"); return
        }
        #expect(decoded.preferredKind == .bundled)
        #expect(decoded.preferenceGeneration == 7)
        #expect(decoded.issuedAt == 9_000_000)
        #expect(decoded.lastCompletedHandoverGeneration == 3)
        #expect(decoded.issuingIdentity == issuingIdentity)
        // MAC bytes survive round-trip.
        #expect(decoded.preferenceMAC == original.preferenceMAC)
    }
}
