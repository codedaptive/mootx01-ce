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
//   two legitimate writers; conflict detection = monotonic + MAC +
//          atomic replace

// MARK: - Monotonic generation enforcement on write

@Suite("ProviderPreferenceStore P3 monotonic write enforcement")
struct PreferenceStoreMonotonicWriteTests {

    @Test("monotonic downgrade write is refused")
    func downgradeRefused() throws {
        let env = PreferenceScratch()
        // Write generation 5.
        try env.store.write(makePreference(generation: 5))
        // Attempt to write generation 3 — must throw.
        #expect(throws: DaemonProviderError.generationFault(.overflow)) {
            try env.store.write(makePreference(generation: 3))
        }
        // The store must still read generation 5 after the refused write.
        if case .verified(_, let gen) = env.store.load() {
            #expect(gen == 5)
        } else {
            Issue.record("store should still read generation 5")
        }
    }

    @Test("equal-generation write is refused (not a strict advance)")
    func equalGenerationRefused() throws {
        let env = PreferenceScratch()
        try env.store.write(makePreference(generation: 2))
        #expect(throws: DaemonProviderError.generationFault(.overflow)) {
            try env.store.write(makePreference(generation: 2))
        }
    }

    @Test("strict advance write succeeds")
    func strictAdvanceSucceeds() throws {
        let env = PreferenceScratch()
        try env.store.write(makePreference(generation: 1))
        try env.store.write(makePreference(generation: 2))
        if case .verified(_, let gen) = env.store.load() {
            #expect(gen == 2)
        } else {
            Issue.record("expected .verified after two writes")
        }
    }

}
