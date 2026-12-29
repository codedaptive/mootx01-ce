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

// MARK: - Rollback detection on read

@Suite("ProviderPreferenceStore P3 rollback detection on read")
struct PreferenceStoreRollbackReadTests {

    @Test("a lower generation on disk is refused on read (rollback)")
    func rollbackDetectedOnRead() throws {
        let env = PreferenceScratch()
        try env.store.write(makePreference(generation: 5))
        // Caller previously saw generation 5; a record claiming generation 3
        // is a rollback.
        let obs = env.store.load(minimumExpectedGeneration: 5)
        if case .verified(_, let gen) = obs {
            #expect(gen >= 5, "generation 5 meets the floor of 5")
            _ = gen  // silence unused warning
        }
        // Simulate a disk record that has been replaced with a lower-generation
        // record (adversarial scenario) by writing gen=3 directly to disk
        // bypassing the store's monotonic write gate.
        let low = makePreference(generation: 3)
        try low.encoded().write(to: env.fileURL, options: .atomic)
        // Now reading with minimumExpectedGeneration=5 must refuse.
        let obs2 = env.store.load(minimumExpectedGeneration: 5)
        #expect(obs2 == .invalid, "gen 3 < min 5 is a rollback → .invalid")
    }

    @Test("equal generation meets the minimum floor (not a rollback)")
    func equalGenerationMeetsFloor() throws {
        let env = PreferenceScratch()
        try env.store.write(makePreference(generation: 4))
        let obs = env.store.load(minimumExpectedGeneration: 4)
        if case .verified(_, let gen) = obs {
            #expect(gen == 4)
        } else {
            Issue.record("gen=4 meets floor=4, expected .verified")
        }
    }
}
