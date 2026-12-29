import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider

// MARK: - Preference record and store tests
//
// Covers the preference policy:
//   ProviderPreferenceStore: atomic replace, fail-closed reads,
//          monotonic generation enforcement on write AND rollback detection
//          on read
//   ProviderPreferenceObservation summary (never raw bytes)

// MARK: - ProviderPreferenceStore round-trip and atomics

@Suite("ProviderPreferenceStore P3 durable round-trip")
struct PreferenceStoreRoundTripTests {

    @Test("write and load produces a verified observation")
    func writeLoadVerified() throws {
        let env = PreferenceScratch()
        let pref = makePreference(kind: .direct, generation: 1)
        try env.store.write(pref)
        let obs = env.store.load()
        if case .verified(let kind, let gen) = obs {
            #expect(kind == .direct)
            #expect(gen == 1)
        } else {
            Issue.record("expected .verified, got \(obs)")
        }
    }

    @Test("absent file produces .none observation")
    func absentProducesNone() {
        let env = PreferenceScratch()
        #expect(env.store.load() == .none)
    }
}
