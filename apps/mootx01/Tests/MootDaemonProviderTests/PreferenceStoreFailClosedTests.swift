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

// MARK: - Fail-closed reads

@Suite("ProviderPreferenceStore P3 fail-closed reads")
struct PreferenceStoreFailClosedTests {

    @Test("a corrupt (unparseable) record on disk returns .none")
    func corruptRecordNone() throws {
        let env = PreferenceScratch()
        // Write garbage bytes directly to the file location.
        try Data("not-json".utf8).write(to: env.fileURL, options: .atomic)
        #expect(env.store.load() == .none)
    }

    @Test("a wrong-MAC record returns .invalid")
    func wrongMACInvalid() throws {
        let env = PreferenceScratch()
        // Write a structurally valid record but with a flipped MAC bit.
        var pref = makePreference(generation: 1)
        pref.preferenceMAC[0] ^= 0xFF
        try pref.encoded().write(to: env.fileURL, options: .atomic)
        #expect(env.store.load() == .invalid)
    }

    @Test("a wrong-domain (alternate K_install) record returns .invalid")
    func wrongDomainInvalid() throws {
        let env = PreferenceScratch()
        // Sign with alternateRoot — the store uses preferenceRoot, so MAC fails.
        let pref = makePreference(generation: 1, root: alternateRoot)
        try pref.encoded().write(to: env.fileURL, options: .atomic)
        #expect(env.store.load() == .invalid)
    }

    @Test("an extra-key record (JSON injection) returns .none")
    func extraKeyNone() throws {
        let env = PreferenceScratch()
        let pref = makePreference(generation: 1)
        let json = String(decoding: pref.encoded(), as: UTF8.self)
            .replacingOccurrences(of: "{", with: "{\"injected\":\"x\",")
        try Data(json.utf8).write(to: env.fileURL, options: .atomic)
        #expect(env.store.load() == .none)
    }

    @Test("a truncated record returns .none (not a crash)")
    func truncatedNone() throws {
        let env = PreferenceScratch()
        let truncated = makePreference(generation: 1).encoded().dropLast(10)
        try Data(truncated).write(to: env.fileURL, options: .atomic)
        #expect(env.store.load() == .none)
    }

}
