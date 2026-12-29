import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider

// MARK: - Preference record and store tests
//
// Covers the preference policy:
//   MAC: domain separation, constant-time verify, exact key set

// MARK: - On-disk exact key set enforcement

@Suite("ProviderPreference P2 strictJSONObject (on-disk exact key set)")
struct PreferenceDecodeExactKeySetTests {

    @Test("decode returns nil for an extra key in the JSON")
    func extraKeyFails() {
        let pref = makePreference()
        var data = pref.encoded()
        // Inject an extra key.
        let json = String(decoding: data, as: UTF8.self)
        let injected = json.replacingOccurrences(
            of: "{", with: "{\"extraKey\":\"sneaky\","
        )
        data = Data(injected.utf8)
        #expect(ProviderPreference.decode(data) == nil)
    }

    @Test("decode returns nil for a missing required key")
    func missingKeyFails() {
        // Build a JSON object missing "issuedAt".
        let object: [String: Any] = [
            "preferredKind": "direct-install",
            "preferenceGeneration": "1",
            "lastCompletedHandoverGeneration": "0",
            "issuingTeamIdentifier": testTeam,
            "issuingBundleIdentifier": "com.test",
            "issuingSigningClass": "developer-id",
            "preferenceMAC": "AAAA",
        ]
        guard let data = try? JSONSerialization.data(withJSONObject: object) else { return }
        #expect(ProviderPreference.decode(data) == nil)
    }

    @Test("decode returns nil for truncated / invalid JSON bytes")
    func truncatedFails() {
        let pref = makePreference()
        let data = pref.encoded().dropLast(5)
        #expect(ProviderPreference.decode(Data(data)) == nil)
    }

    @Test("decode returns nil for an unknown preferredKind rawValue")
    func unknownKindFails() {
        let pref = makePreference()
        var json = String(decoding: pref.encoded(), as: UTF8.self)
        json = json.replacingOccurrences(of: "direct-install", with: "unknown-kind")
        #expect(ProviderPreference.decode(Data(json.utf8)) == nil)
    }
}
