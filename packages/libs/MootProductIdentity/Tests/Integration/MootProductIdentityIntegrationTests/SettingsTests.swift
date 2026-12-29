// SettingsTests.swift
//
// Verifies these contracts for MootProductIdentity.Settings:
//   (a) absent key → load() returns nil → caller uses its computed default
//   (b) key set to a scratch path → load() returns that path
//   (c) seedDefaultsIfAbsent writes once on a fresh directory, leaves a
//       pre-set value alone on a second call (idempotency)
//   (d) C-2: a seeded default is nested under the configuration directory
//   (e) an unreadable config.json is never overwritten, and it reads as defaults.
//       Unreadable is the shipped readability rule (ConfigJSONText: a byte order
//       mark, a repeated key, a trailing comma, an out-of-bound number, UTF-16, a
//       control byte, nesting past 64), plus invalid UTF-8 and modes 0o000 and 0o200
//       (B-8a). The seeder returns false and the writers throw, and the bytes
//       (and mode) stay unchanged. A readable file that is not a JSON object, an
//       empty or whitespace-only file, and a `daemon` value that is not an object
//       are refused the same way (B-14).
//   (g) a write through a symbolic link replaces the file the link names, never
//       the link; it keeps that file's permission bits and leaves no temporary
//       entry behind.
//   (h) a link chain that loops, holds more than 40 links, or ends at a directory
//       is refused by every entry point, and no link or file changes.
//   (i) a removal the writer cannot reach (a config directory it cannot search, or a
//       path that runs through a regular file) throws a WriteError, and no file changes.

import CoreFoundation
import Foundation
import Testing
@testable import MootProductIdentity
import MootProductIdentityTestSupport

@Suite("MootProductIdentity.Settings")
struct SettingsTests {

    // MARK: Helpers

    private func writeConfig(_ json: String, to dir: URL) throws {
        let url = dir.appendingPathComponent("config.json")
        try json.data(using: .utf8)!.write(to: url)
    }

    /// Writes raw bytes as config.json, for vectors that are not valid text.
    private func writeBytes(_ bytes: Data, to dir: URL) throws {
        try bytes.write(to: dir.appendingPathComponent("config.json"))
    }

    /// The unreadable `config.json` vectors U1-U7 of the readability rule
    /// (`ConfigJSONText`). Each holds `daemon.stats_store` = "/x", so a reader that
    /// accepted the file would find the key. Every consumer refuses the whole file,
    /// so no vector may yield a value from it.
    private func unreadableVectors() -> [(name: String, bytes: Data)] {
        let objectText = #"{"daemon":{"stats_store":"/x"}}"#
        // U1: a UTF-8 byte order mark before the object.
        let bom = Data([0xEF, 0xBB, 0xBF]) + Data(objectText.utf8)
        // U2: the same key twice in one object; a lenient parse keeps one of the two values.
        let repeatedKey = Data(#"{"daemon":{"stats_store":"/x"},"daemon":{"stats_store":"/y"}}"#.utf8)
        // U3: a trailing comma before the closing brace.
        let trailingComma = Data(#"{"daemon":{"stats_store":"/x"},}"#.utf8)
        // U4: a number outside the bounds the rule reads alike (1e400 overflows a double).
        let outOfBound = Data(#"{"n":1e400,"daemon":{"stats_store":"/x"}}"#.utf8)
        // U5: the same object in UTF-16LE, with no byte order mark.
        let utf16 = objectText.data(using: .utf16LittleEndian)!
        // U6: a control byte (0x01) between the members.
        let controlByte = Data(#"{"daemon":{"stats_store":"/x"}"#.utf8) + Data([0x01]) + Data("}".utf8)
        // U7: 65 levels of containers including the root, one past the 64-level limit.
        let deep = String(repeating: "[", count: 64) + String(repeating: "]", count: 64)
        let tooDeep = Data((#"{"daemon":{"stats_store":"/x"},"deep":"# + deep + "}").utf8)
        return [
            ("U1 byte order mark", bom),
            ("U2 repeated key", repeatedKey),
            ("U3 trailing comma", trailingComma),
            ("U4 out-of-bound number", outOfBound),
            ("U5 UTF-16LE", utf16),
            ("U6 control byte", controlByte),
            ("U7 nesting 65", tooDeep),
        ]
    }

    /// Readable JSON whose top level is not an object (B-14): an array, a string,
    /// a number and null. The rule reads each as well-formed, so only the object
    /// check refuses them.
    private func nonObjectVectors() -> [(name: String, bytes: Data)] {
        [
            ("array", Data("[1,2]".utf8)),
            ("string", Data(#""text""#.utf8)),
            ("number", Data("42".utf8)),
            ("null", Data("null".utf8)),
        ]
    }

    /// Text that is not JSON at all. The rule refuses it as not well-formed, so it
    /// is unreadable and holds no settings object.
    private func notJSONVectors() -> [(name: String, bytes: Data)] {
        [("not json", Data("not json".utf8))]
    }

    /// The empty file and the whitespace-only file. The rule refuses both as not
    /// well-formed, so they hold no settings and no object.
    private func blankVectors() -> [(name: String, bytes: Data)] {
        [("empty", Data()), ("whitespace", Data("  \n".utf8))]
    }

    /// The `Settings` a directory with no config.json loads to. An unreadable file
    /// must load to this value in every field, so comparing descriptions checks
    /// every field, not only the key under test.
    private func missingFileDescription(in scratch: ScratchDirectories) throws -> String {
        let dir = try scratch.makeDirectory()
        return String(describing: MootProductIdentity.Settings.load(configurationDirectory: dir))
    }

    /// Seeds a directory whose config.json holds `bytes` and checks the refusal:
    /// the seeder returns `false`, and the file keeps every byte it had.
    private func expectSeedRefusesUntouched(_ name: String, _ bytes: Data, in scratch: ScratchDirectories) throws {
        let dir = try scratch.makeDirectory()
        let url = dir.appendingPathComponent("config.json")
        try writeBytes(bytes, to: dir)
        let defaultPath = dir.appendingPathComponent("moot-mgr/stats.sqlite").path

        let written = MootProductIdentity.Settings.seedDefaultsIfAbsent(
            defaultStatsStorePath: defaultPath,
            configurationDirectory: dir
        )

        #expect(written == false, "\(name): seedDefaultsIfAbsent must refuse this config.json")
        #expect(try Data(contentsOf: url) == bytes, "\(name): a refused config.json must keep its bytes")
    }

    /// Runs a writer and returns the reason its `WriteError` names, or nil when it
    /// does not throw. Any other error comes back as its description, so a test
    /// that compares reasons fails on a different error instead of passing on it.
    private func refusalReason(_ write: () throws -> Void) -> String? {
        do {
            try write()
            return nil
        } catch let error as MootProductIdentity.Settings.WriteError {
            return error.reason
        } catch {
            return "\(error)"
        }
    }

    // MARK: The mootai child's limits (`mootai.*`)

    /// A positive integer is read; zero, a Bool, or a string keeps the default.
    @Test func mootaiLimits_readTheirKeysAndKeepTheDefaultsOtherwise() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        let defaults = MootProductIdentity.Settings.load(configurationDirectory: dir)
        let standard: [Int] = [defaults.mootaiIdleSeconds, defaults.mootaiMaximumRequests]
        #expect(standard == [120, 256])
        try writeConfig(#"{"mootai":{"idle_seconds":30,"maximum_requests":0,"load_timeout_seconds":true}}"#, to: dir)
        let set = MootProductIdentity.Settings.load(configurationDirectory: dir)
        let read: [Int] = [set.mootaiIdleSeconds, set.mootaiMaximumRequests]
        #expect(read == [30, 256])
        try writeConfig(#"{"mootai":{"idle_seconds":"x"}}"#, to: dir)
        let malformed = MootProductIdentity.Settings.load(configurationDirectory: dir)
        #expect(malformed.mootaiIdleSeconds == 120)
    }

    // MARK: Float literals are malformed for integer keys (B-10)

    /// A JSON number with a fraction or an exponent is a float, and a float is
    /// malformed for an integer key, whether fractional (16.5) or whole-valued
    /// (7.0, 1e3, 30.0, 1E3). Each such key keeps its default, across `duties.*`,
    /// `context_distill.*` and `mootai.*`. The integer control in the same file
    /// shape is read as written.
    @Test func floatLiterals_keepTheDefaultForIntegerKeys() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        try writeConfig(#"{"duties":{"fact_extraction_batch":7.0,"subject_backfill_batch":16.5},"context_distill":{"reference_expansion_max_ratio":1e3},"mootai":{"idle_seconds":30.0,"maximum_requests":1E3}}"#, to: dir)
        let floats = MootProductIdentity.Settings.load(configurationDirectory: dir)
        #expect(floats.dutyFactExtractionBatch == 16)
        #expect(floats.dutySubjectBackfillBatch == 32)
        #expect(floats.contextDistillReferenceExpansionMaxRatio == 64)
        #expect(floats.mootaiIdleSeconds == 120)
        #expect(floats.mootaiMaximumRequests == 256)
        try writeConfig(#"{"duties":{"fact_extraction_batch":7},"mootai":{"idle_seconds":30}}"#, to: dir)
        let integers = MootProductIdentity.Settings.load(configurationDirectory: dir)
        #expect(integers.dutyFactExtractionBatch == 7)
        #expect(integers.mootaiIdleSeconds == 30)
    }

    // MARK: (a) Absent key → nil

    @Test func absentFile_returnsNilStatsStore() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        let settings = MootProductIdentity.Settings.load(configurationDirectory: dir)
        #expect(settings.daemonStatsStore == nil,
                "absent config.json must yield nil so callers use their computed default")
    }

    @Test func presentFileAbsentKey_returnsNilStatsStore() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        // File exists but has no daemon.stats_store key.
        try writeConfig(#"{"daemon":{}}"#, to: dir)
        let settings = MootProductIdentity.Settings.load(configurationDirectory: dir)
        #expect(settings.daemonStatsStore == nil,
                "present file without daemon.stats_store must yield nil")
    }

    @Test func emptyStringValue_treatedAsAbsent() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        try writeConfig(#"{"daemon":{"stats_store":""}}"#, to: dir)
        let settings = MootProductIdentity.Settings.load(configurationDirectory: dir)
        #expect(settings.daemonStatsStore == nil,
                "an empty string in the file must be treated as absent")
    }

    // MARK: (b) Key set → that path is returned

    @Test func keySet_returnsOverridePath() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        let overridePath = dir.appendingPathComponent("custom-stats.sqlite").path
        try writeConfig(#"{"daemon":{"stats_store":"\#(overridePath)"}}"#, to: dir)
        let settings = MootProductIdentity.Settings.load(configurationDirectory: dir)
        #expect(settings.daemonStatsStore == overridePath,
                "daemon.stats_store in config.json must be returned verbatim")
    }

    @Test func keySet_unknownKeysAreIgnored() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        let overridePath = dir.appendingPathComponent("custom-stats.sqlite").path
        // Extra keys in the JSON must not affect parsing.
        try writeConfig(
            #"{"daemon":{"stats_store":"\#(overridePath)","future_key":"ignored"},"other_section":{}}"#,
            to: dir
        )
        let settings = MootProductIdentity.Settings.load(configurationDirectory: dir)
        #expect(settings.daemonStatsStore == overridePath,
                "unknown keys must be ignored; the known key must still be returned")
    }

    // MARK: Unreadable config.json loads as defaults

    /// Every unreadable vector loads as the defaults in every field, so no
    /// consumer reads a value out of a file the readability rule refuses.
    @Test func unreadableConfig_loadsAsAllDefaults() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let defaults = try missingFileDescription(in: scratch)
        for vector in unreadableVectors() {
            let dir = try scratch.makeDirectory()
            try writeBytes(vector.bytes, to: dir)
            let loaded = MootProductIdentity.Settings.load(configurationDirectory: dir)
            #expect(loaded.daemonStatsStore == nil, "\(vector.name): daemon.stats_store must not be read")
            #expect(String(describing: loaded) == defaults, "\(vector.name): every setting must hold its default")
        }
    }

    /// An empty file and a whitespace-only file are not settings: they load as the defaults.
    @Test func emptyOrWhitespaceConfig_loadsAsAllDefaults() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let defaults = try missingFileDescription(in: scratch)
        for vector in blankVectors() {
            let dir = try scratch.makeDirectory()
            try writeBytes(vector.bytes, to: dir)
            let loaded = MootProductIdentity.Settings.load(configurationDirectory: dir)
            #expect(loaded.daemonStatsStore == nil, "\(vector.name): daemon.stats_store must not be read")
            #expect(String(describing: loaded) == defaults, "\(vector.name): every setting must hold its default")
        }
    }

    // MARK: (c) seedDefaultsIfAbsent — idempotency

    @Test func seed_writesDefaultWhenAbsent() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        let defaultPath = dir.appendingPathComponent("moot-mgr/stats.sqlite").path
        let written = MootProductIdentity.Settings.seedDefaultsIfAbsent(
            defaultStatsStorePath: defaultPath,
            configurationDirectory: dir
        )
        #expect(written == true, "seedDefaultsIfAbsent must return true on a fresh directory")
        let settings = MootProductIdentity.Settings.load(configurationDirectory: dir)
        #expect(settings.daemonStatsStore == defaultPath,
                "after seeding, load() must return the seeded default path")
    }

    @Test func seed_preservesPreSetValue() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        let customPath = dir.appendingPathComponent("operator-chosen.sqlite").path
        // Operator pre-set the key before install ran.
        try writeConfig(#"{"daemon":{"stats_store":"\#(customPath)"}}"#, to: dir)

        let defaultPath = dir.appendingPathComponent("moot-mgr/stats.sqlite").path
        let written = MootProductIdentity.Settings.seedDefaultsIfAbsent(
            defaultStatsStorePath: defaultPath,
            configurationDirectory: dir
        )
        #expect(written == true, "seedDefaultsIfAbsent must return true (key already present)")
        let settings = MootProductIdentity.Settings.load(configurationDirectory: dir)
        #expect(settings.daemonStatsStore == customPath,
                "seedDefaultsIfAbsent must NOT overwrite a pre-set value")
    }

    // MARK: (e) an unreadable config.json is never overwritten

    /// A `config.json` whose bytes are not valid UTF-8 cannot be read as
    /// settings text, so the seeder must refuse to write over it: it returns
    /// `false` and the file keeps every byte it had.
    @Test func seed_leavesInvalidUTF8FileUntouched() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        let url = dir.appendingPathComponent("config.json")
        // 0xFF and 0xFE never occur in UTF-8; 0xC3 0x28 is a truncated two-byte sequence.
        let original = Data([0xFF, 0xFE, 0x00, 0x7B, 0xC3, 0x28])
        try original.write(to: url)
        let defaultPath = dir.appendingPathComponent("moot-mgr/stats.sqlite").path

        let written = MootProductIdentity.Settings.seedDefaultsIfAbsent(
            defaultStatsStorePath: defaultPath,
            configurationDirectory: dir
        )

        #expect(written == false,
                "seedDefaultsIfAbsent must return false for a config.json that is not valid UTF-8")
        let after = try Data(contentsOf: url)
        #expect(after == original,
                "an invalid-UTF-8 config.json must be byte-identical after the seeder runs")
    }

    /// A `config.json` that exists but cannot be read (mode `0o000`) must be
    /// left alone: the seeder returns `false`, and the file keeps its bytes and
    /// its mode. Root bypasses POSIX permission checks, so the test is
    /// disabled when the process runs as root.
    @Test(.enabled(if: getuid() != 0, "POSIX permissions do not bind root"))
    func seed_leavesPermissionDeniedFileUntouched() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        let url = dir.appendingPathComponent("config.json")
        let original = Data(#"{"other":1}"#.utf8)
        try original.write(to: url)
        let fm = FileManager.default
        try fm.setAttributes([.posixPermissions: 0o000], ofItemAtPath: url.path)
        // Restore a usable mode on every exit path, including a failed
        // expectation, so the temporary directory can always be deleted.
        defer { try? fm.setAttributes([.posixPermissions: 0o644], ofItemAtPath: url.path) }
        let defaultPath = dir.appendingPathComponent("moot-mgr/stats.sqlite").path

        let written = MootProductIdentity.Settings.seedDefaultsIfAbsent(
            defaultStatsStorePath: defaultPath,
            configurationDirectory: dir
        )

        #expect(written == false,
                "seedDefaultsIfAbsent must return false for a config.json it cannot read")
        // stat() needs only search permission on the directory, so the mode is
        // observable while the bytes are not. This check pins that the seeder
        // kept the mode; the byte comparison below catches a rewrite.
        let mode = try fm.attributesOfItem(atPath: url.path)[.posixPermissions] as? NSNumber
        #expect(mode?.intValue == 0o000,
                "the unreadable config.json must keep its mode after the seeder runs")
        // Restore readability, then compare the bytes.
        try fm.setAttributes([.posixPermissions: 0o644], ofItemAtPath: url.path)
        let after = try Data(contentsOf: url)
        #expect(after == original,
                "an unreadable config.json must be byte-identical after the seeder runs")
    }

    /// A `config.json` with mode `0o200` is writable but not readable. It isolates
    /// the read guard: a seeder that refuses only when the file cannot be written
    /// would overwrite it, because the owner can write it. The seeder returns
    /// `false`, and the file keeps its bytes and its mode. Root bypasses POSIX
    /// permission checks, so the test is disabled when the process runs as root.
    @Test(.enabled(if: getuid() != 0, "POSIX permissions do not bind root"))
    func seed_leavesWriteOnlyFileUntouched() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        let url = dir.appendingPathComponent("config.json")
        let original = Data(#"{"other":1}"#.utf8)
        try original.write(to: url)
        let fm = FileManager.default
        try fm.setAttributes([.posixPermissions: 0o200], ofItemAtPath: url.path)
        // Restore a usable mode on every exit path, including a failed
        // expectation, so the temporary directory can always be deleted.
        defer { try? fm.setAttributes([.posixPermissions: 0o644], ofItemAtPath: url.path) }
        let defaultPath = dir.appendingPathComponent("moot-mgr/stats.sqlite").path

        let written = MootProductIdentity.Settings.seedDefaultsIfAbsent(
            defaultStatsStorePath: defaultPath,
            configurationDirectory: dir
        )

        #expect(written == false,
                "seedDefaultsIfAbsent must return false for a config.json it cannot read")
        let mode = try fm.attributesOfItem(atPath: url.path)[.posixPermissions] as? NSNumber
        #expect(mode?.intValue == 0o200,
                "the write-only config.json must keep its mode after the seeder runs")
        // Restore readability, then compare the bytes.
        try fm.setAttributes([.posixPermissions: 0o644], ofItemAtPath: url.path)
        let after = try Data(contentsOf: url)
        #expect(after == original,
                "a write-only config.json must be byte-identical after the seeder runs")
    }

    /// Every unreadable vector (U1-U7) is refused even though each holds
    /// `daemon.stats_store`: the value inside an unreadable file is not trusted,
    /// so the seeder does not report the key as set. It returns `false` and the
    /// bytes stay unchanged.
    @Test func seed_refusesEveryUnreadableVectorAndLeavesItUntouched() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        for vector in unreadableVectors() {
            try expectSeedRefusesUntouched(vector.name, vector.bytes, in: scratch)
        }
    }

    /// An empty or whitespace-only config.json, and text that is not JSON, hold no
    /// settings object. The rule refuses them, so the seeder refuses them and
    /// leaves them untouched.
    @Test func seed_refusesTextWithNoSettingsObjectAndLeavesItUntouched() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        for vector in blankVectors() + notJSONVectors() {
            try expectSeedRefusesUntouched(vector.name, vector.bytes, in: scratch)
        }
    }

    /// Readable text that is not a JSON object is refused (B-14): the seeder
    /// returns `false` and the file keeps its bytes, so text the
    /// operator wrote is never discarded. The refusal is for the content; the
    /// unreadable vectors above are refused for their bytes.
    @Test func seed_refusesReadableNonObjectText() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        for vector in nonObjectVectors() {
            try expectSeedRefusesUntouched(vector.name, vector.bytes, in: scratch)
        }
    }

    /// A `daemon` value that is not an object (a number, a string, an array, or
    /// null) is refused, so the seeder returns `false` and the file keeps every
    /// byte, sibling keys included.
    @Test func seed_refusesNonObjectDaemonValueAndKeepsTheFile() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        for text in [#"{"daemon":5,"keep":1}"#, #"{"daemon":"s"}"#, #"{"daemon":[1]}"#, #"{"daemon":null}"#] {
            try expectSeedRefusesUntouched(text, Data(text.utf8), in: scratch)
        }
    }

    /// A readable object without a `daemon` key gets the default under
    /// `daemon.stats_store`, and its other keys are kept.
    @Test func seed_addsTheDefaultToAnObjectWithoutDaemonAndKeepsItsKeys() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        try writeConfig(#"{"keep":1}"#, to: dir)
        let defaultPath = dir.appendingPathComponent("moot-mgr/stats.sqlite").path

        let written = MootProductIdentity.Settings.seedDefaultsIfAbsent(
            defaultStatsStorePath: defaultPath,
            configurationDirectory: dir
        )

        #expect(written == true, "seedDefaultsIfAbsent must write into a readable object without daemon")
        let data = try Data(contentsOf: dir.appendingPathComponent("config.json"))
        let root = try JSONSerialization.jsonObject(with: data) as? [String: Any]
        let keep = root?["keep"] as? Int
        let daemon = root?["daemon"] as? [String: Any]
        let stored = daemon?["stats_store"] as? String
        #expect(keep == 1, "the sibling key must be kept")
        #expect(stored == defaultPath, "daemon.stats_store must be set to the default")
    }

    /// A `daemon` object without `stats_store` gets the default added, and its
    /// other keys are kept.
    @Test func seed_addsTheStatsStoreToADaemonObjectAndKeepsItsKeys() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        try writeConfig(#"{"daemon":{"other":1}}"#, to: dir)
        let defaultPath = dir.appendingPathComponent("moot-mgr/stats.sqlite").path

        let written = MootProductIdentity.Settings.seedDefaultsIfAbsent(
            defaultStatsStorePath: defaultPath,
            configurationDirectory: dir
        )

        #expect(written == true, "seedDefaultsIfAbsent must write into a daemon object without stats_store")
        let data = try Data(contentsOf: dir.appendingPathComponent("config.json"))
        let root = try JSONSerialization.jsonObject(with: data) as? [String: Any]
        let daemon = root?["daemon"] as? [String: Any]
        let other = daemon?["other"] as? Int
        let stored = daemon?["stats_store"] as? String
        #expect(other == 1, "the daemon sibling key must be kept")
        #expect(stored == defaultPath, "daemon.stats_store must be set to the default")
    }

    // MARK: (d) C-2 — default path is under Storage.configurationDirectory

    /// `Storage.configurationDirectory` is the canonical product configuration
    /// directory used as the default parameter in `Settings.load()` and
    /// `Settings.seedDefaultsIfAbsent()`. This test verifies:
    ///   - The production directory is an absolute, non-empty path (so code
    ///     that reads it without injection never has a silent empty root).
    ///   - A path seeded into an injected scratch directory is nested under
    ///     that directory — confirming the seeder and the readers use the same
    ///     root, and that no resident builds a hand-crafted platform path that
    ///     could diverge from the product identity (C-2).
    ///
    /// Note: this test reads the Swift `Storage.configurationDirectory`
    /// (Application Support) and an injected seed root. It says nothing about
    /// `Storage.unixDataFolder`, which LatticeLib's `NovelPoolSubmitter` reads on its
    /// non-Apple branch.
    @Test func settingsResolvesUnderConfigurationDirectory() throws {
        let prodDir = MootProductIdentity.Storage.configurationDirectory
        #expect(!prodDir.path.isEmpty, "Storage.configurationDirectory must be non-empty")
        #expect(prodDir.path.hasPrefix("/"), "Storage.configurationDirectory must be absolute")

        // A seeded default path is nested under the injected directory.
        // The canonical default is <config-dir>/moot-mgr/stats.sqlite.
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let injected = try scratch.makeDirectory()
        let defaultPath = injected
            .appendingPathComponent("moot-mgr", isDirectory: true)
            .appendingPathComponent("stats.sqlite", isDirectory: false)
            .path
        _ = MootProductIdentity.Settings.seedDefaultsIfAbsent(
            defaultStatsStorePath: defaultPath,
            configurationDirectory: injected
        )
        let loaded = MootProductIdentity.Settings.load(configurationDirectory: injected)
        #expect(
            loaded.daemonStatsStore?.hasPrefix(injected.path) == true,
            "seeded default must be under the injected configuration directory (C-2)"
        )
    }

    @Test func seed_idempotent_secondCallPreservesFirstDefault() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        let defaultPath = dir.appendingPathComponent("moot-mgr/stats.sqlite").path
        // First call: seeds the default.
        _ = MootProductIdentity.Settings.seedDefaultsIfAbsent(
            defaultStatsStorePath: defaultPath,
            configurationDirectory: dir
        )
        // Second call with the same default: must not change anything.
        let secondResult = MootProductIdentity.Settings.seedDefaultsIfAbsent(
            defaultStatsStorePath: defaultPath,
            configurationDirectory: dir
        )
        #expect(secondResult == true, "second seedDefaultsIfAbsent must return true")
        let settings = MootProductIdentity.Settings.load(configurationDirectory: dir)
        #expect(settings.daemonStatsStore == defaultPath,
                "second seedDefaultsIfAbsent must leave the seeded value intact")
    }

    // MARK: seedDefaultsIfAbsent — the file it leaves behind (B-14, B-20)

    /// SPEC B-14: a `config.json` the seeder cannot rewrite keeps every byte it had.
    /// The file is a valid object whose `daemon` object lacks `stats_store`, so the
    /// seeder would rewrite it, and its directory is read-only (`0o555`), so no new
    /// file can be created beside it. The seeder returns `false`, the bytes are
    /// unchanged, and the directory holds only `config.json`: no temporary sibling
    /// remains. The seeder writes atomically (SPEC I-8, B-14): a temporary sibling,
    /// then a rename, so a failed write leaves the existing file unchanged. Root bypasses
    /// POSIX permission checks, so the test is disabled when the process runs as root.
    @Test(.enabled(if: getuid() != 0, "POSIX permissions do not bind root"))
    func seed_failedRewriteKeepsTheFileBytesAndLeavesNoTempSibling() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        let url = dir.appendingPathComponent("config.json")
        let original = Data(#"{"daemon":{"other":1},"keep":2}"#.utf8)
        try original.write(to: url)
        let fm = FileManager.default
        try fm.setAttributes([.posixPermissions: 0o555], ofItemAtPath: dir.path)
        // Restore a usable mode on every exit path, including a failed
        // expectation, so the temporary directory can always be deleted.
        defer { try? fm.setAttributes([.posixPermissions: 0o755], ofItemAtPath: dir.path) }
        let defaultPath = dir.appendingPathComponent("moot-mgr/stats.sqlite").path

        let written = MootProductIdentity.Settings.seedDefaultsIfAbsent(
            defaultStatsStorePath: defaultPath,
            configurationDirectory: dir
        )

        #expect(written == false,
                "seedDefaultsIfAbsent must return false when it cannot rewrite config.json")
        #expect(try Data(contentsOf: url) == original,
                "a config.json whose rewrite failed must keep every byte it had (B-14)")
        #expect(try fm.contentsOfDirectory(atPath: dir.path) == ["config.json"],
                "a failed rewrite must leave no temporary sibling beside config.json")
    }

    /// SPEC B-14: a seed into a directory that holds no `config.json` creates the
    /// file with the default under `daemon.stats_store`. The directory must then
    /// hold exactly that one file, with no other entry left by the write.
    @Test func seed_writeIntoEmptyDirectoryLeavesOnlyConfigJSON() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        let defaultPath = dir.appendingPathComponent("moot-mgr/stats.sqlite").path

        let written = MootProductIdentity.Settings.seedDefaultsIfAbsent(
            defaultStatsStorePath: defaultPath,
            configurationDirectory: dir
        )

        #expect(written == true, "seedDefaultsIfAbsent must create config.json in an empty directory")
        #expect(try FileManager.default.contentsOfDirectory(atPath: dir.path) == ["config.json"],
                "a successful seed must leave exactly config.json in the directory")
    }

    /// SPEC B-20: the path is written with `/` unescaped, so it reads as written in
    /// `config.json`. A JSON encoder may escape each `/` as `\/`; the file text must
    /// not contain that escape. Only the JSON value is the contract, so the test also
    /// parses the file and checks `daemon.stats_store` for the path as a value.
    @Test func seed_writesThePathWithSlashesUnescaped() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        let url = dir.appendingPathComponent("config.json")
        let path = "/var/lib/moot/stats.sqlite"

        let written = MootProductIdentity.Settings.seedDefaultsIfAbsent(
            defaultStatsStorePath: path,
            configurationDirectory: dir
        )

        #expect(written == true, "seedDefaultsIfAbsent must create config.json in an empty directory")
        let text = try String(contentsOf: url, encoding: .utf8)
        #expect(!text.contains("\\/"),
                "config.json must write '/' unescaped, never as the escape backslash-slash (B-20)")
        #expect(text.contains("\"\(path)\""),
                "the seeded path must appear in config.json as written (B-20)")
        let root = try JSONSerialization.jsonObject(with: Data(text.utf8)) as? [String: Any]
        let daemon = root?["daemon"] as? [String: Any]
        let stored = daemon?["stats_store"] as? String
        #expect(stored == path, "daemon.stats_store must hold the seeded path as its JSON value (B-20)")
    }

    // MARK: (f) fact_extraction keys — present, absent, and empty-string

    @Test func factExtractionKeys_allPresent_returnValues() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        let assetPath = "/Volumes/llm_models/coreai/model.aimodel"
        let tokenizerPath = "/Volumes/llm_models/gguf/nuextract/tokenizer.json"
        let version = "nuextract-tiny-v1.5"
        let json = """
        {
          "fact_extraction": {
            "coreai_asset": "\(assetPath)",
            "coreai_tokenizer": "\(tokenizerPath)",
            "native_package": "/pkg",
            "model_version": "\(version)"
          }
        }
        """
        try writeConfig(json, to: dir)
        let settings = MootProductIdentity.Settings.load(configurationDirectory: dir)
        #expect(settings.factExtractionCoreAIAsset == assetPath,
                "fact_extraction.coreai_asset must be returned verbatim when present")
        #expect(settings.factExtractionCoreAITokenizer == tokenizerPath,
                "fact_extraction.coreai_tokenizer must be returned verbatim when present")
        #expect(settings.factExtractionModelVersion == version,
                "fact_extraction.model_version must be returned verbatim when present")
        #expect(settings.factExtractionNativePackage == "/pkg",
                "fact_extraction.native_package must be returned verbatim when present")
    }

    @Test func factExtractionKeys_absent_returnNil() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        // No fact_extraction key at all.
        try writeConfig(#"{"daemon":{"stats_store":"/tmp/stats.sqlite"}}"#, to: dir)
        let settings = MootProductIdentity.Settings.load(configurationDirectory: dir)
        #expect(settings.factExtractionCoreAIAsset == nil,
                "absent fact_extraction.coreai_asset must yield nil")
        #expect(settings.factExtractionCoreAITokenizer == nil,
                "absent fact_extraction.coreai_tokenizer must yield nil")
        #expect(settings.factExtractionModelVersion == nil,
                "absent fact_extraction.model_version must yield nil")
        #expect(settings.factExtractionNativePackage == nil,
                "absent fact_extraction.native_package must yield nil")
    }

    @Test func factExtractionKeys_emptyString_treatedAsAbsent() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        // Keys present but all empty strings — treated the same as absent.
        let json = #"{"fact_extraction":{"coreai_asset":"","coreai_tokenizer":"","native_package":"","model_version":""}}"#
        try writeConfig(json, to: dir)
        let settings = MootProductIdentity.Settings.load(configurationDirectory: dir)
        #expect(settings.factExtractionCoreAIAsset == nil,
                "empty fact_extraction.coreai_asset must be treated as absent")
        #expect(settings.factExtractionCoreAITokenizer == nil,
                "empty fact_extraction.coreai_tokenizer must be treated as absent")
        #expect(settings.factExtractionModelVersion == nil,
                "empty fact_extraction.model_version must be treated as absent")
        #expect(settings.factExtractionNativePackage == nil,
                "empty fact_extraction.native_package must be treated as absent")
    }

    // MARK: Writer and the release catalog key

    @Test func releaseCatalog_readsItsDefaultAndWritesThroughTheWriter() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        #expect(MootProductIdentity.Settings.load(configurationDirectory: dir).modelsReleaseCatalogURL
                == MootProductIdentity.Settings.defaultModelsReleaseCatalogURL)
        try writeConfig(#"{"models":{"release_catalog":""}}"#, to: dir)
        #expect(MootProductIdentity.Settings.load(configurationDirectory: dir).modelsReleaseCatalogURL
                == MootProductIdentity.Settings.defaultModelsReleaseCatalogURL)
        try MootProductIdentity.Settings.writeValues(["release_catalog": "https://example.test/catalog.json"],
            inSection: "models", configurationDirectory: dir)
        #expect(MootProductIdentity.Settings.load(configurationDirectory: dir).modelsReleaseCatalogURL
                == "https://example.test/catalog.json")
    }

    @Test func writeValues_mergesTheKeysInOneWriteAndRefusesAFileThatIsNotAnObject() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        let config = dir.appendingPathComponent("config.json")
        try writeConfig(#"{"daemon":{"stats_store":"/s"},"fact_extraction":{"gguf":"/g","x":7},"other":[1]}"#, to: dir)
        try MootProductIdentity.Settings.writeValues(["selector_package": "/p", "gguf": "/h"], inSection: "fact_extraction",
            configurationDirectory: dir)
        let root = try JSONSerialization.jsonObject(with: Data(contentsOf: config)) as! NSDictionary
        #expect(root == ["daemon": ["stats_store": "/s"], "fact_extraction": ["gguf": "/h", "x": 7, "selector_package": "/p"],
                         "other": [1]] as NSDictionary)
        for (corrupt, reason) in [
            ("[1]", "config.json is not a JSON object"),
            ("not json", "config.json is unreadable"),
            (#"{"fact_extraction":"text"}"#, "config.json fact_extraction is not a JSON object"),
        ] {
            try writeConfig(corrupt, to: dir)
            #expect(refusalReason {
                try MootProductIdentity.Settings.writeValues(["judge_package": "/j", "gguf": "/g"], inSection: "fact_extraction",
                    configurationDirectory: dir)
            } == reason, "writeValues reason for \(corrupt)")
            #expect(try String(contentsOf: config, encoding: .utf8) == corrupt, "a refused write leaves the file unchanged")
        }
        #expect(try FileManager.default.contentsOfDirectory(atPath: dir.path) == ["config.json"])
        // Paths are written unescaped (`/`, never `\/`), as `writeValues` requests with `.withoutEscapingSlashes`.
        try writeConfig("{}", to: dir)
        try MootProductIdentity.Settings.writeValues(["selector_package": "/a/b"], inSection: "fact_extraction",
            configurationDirectory: dir)
        let raw = try String(contentsOf: config, encoding: .utf8)
        #expect(raw.contains("\"/a/b\"") && !raw.contains("\\/"))
    }

    @Test func removeValues_dropsTheKeysKeepsTheRestAndRefusesAFileThatIsNotAnObject() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        let config = dir.appendingPathComponent("config.json")
        try writeConfig(#"{"daemon":{"stats_store":"/s"},"recall":{"effort":"high","candidate_pick":"legacy"},"fact_extraction":{"judge":"on","gguf":"/g"}}"#, to: dir)
        try MootProductIdentity.Settings.removeValues(["effort", "candidate_pick"], fromSection: "recall", configurationDirectory: dir)
        try MootProductIdentity.Settings.removeValues(["judge", "threshold_mode"], fromSection: "fact_extraction", configurationDirectory: dir)
        let root = try JSONSerialization.jsonObject(with: Data(contentsOf: config)) as! NSDictionary
        #expect(root == ["daemon": ["stats_store": "/s"], "fact_extraction": ["gguf": "/g"]] as NSDictionary)
        // Nothing to remove (an absent section or key, or no file) writes nothing.
        let before = try Data(contentsOf: config)
        try MootProductIdentity.Settings.removeValues(["effort"], fromSection: "recall", configurationDirectory: dir)
        try MootProductIdentity.Settings.removeValues(["judge"], fromSection: "fact_extraction", configurationDirectory: dir)
        #expect(try Data(contentsOf: config) == before)
        let empty = try scratch.makeDirectory()
        try MootProductIdentity.Settings.removeValues(["effort"], fromSection: "recall", configurationDirectory: empty)
        #expect(try FileManager.default.contentsOfDirectory(atPath: empty.path).isEmpty)
        for (corrupt, reason) in [
            ("[1]", "config.json is not a JSON object"),
            ("not json", "config.json is unreadable"),
            (#"{"recall":"text"}"#, "config.json recall is not a JSON object"),
        ] {
            try writeConfig(corrupt, to: dir)
            #expect(refusalReason {
                try MootProductIdentity.Settings.removeValues(["effort"], fromSection: "recall", configurationDirectory: dir)
            } == reason, "removeValues reason for \(corrupt)")
            #expect(try String(contentsOf: config, encoding: .utf8) == corrupt, "a refused removal leaves the file unchanged")
        }
        #expect(try FileManager.default.contentsOfDirectory(atPath: dir.path) == ["config.json"])
    }

    // MARK: The writers refuse an unreadable or non-object config.json

    /// `writeValues` refuses every unreadable vector (U1-U7) with a `WriteError`
    /// and leaves the bytes unchanged. `mootx01 models install` depends on this
    /// refusal: it fails rather than rewrite a file the rule cannot read.
    @Test func writeValues_refusesEveryUnreadableVectorAndLeavesItUntouched() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        for vector in unreadableVectors() {
            let dir = try scratch.makeDirectory()
            let url = dir.appendingPathComponent("config.json")
            try writeBytes(vector.bytes, to: dir)
            #expect(throws: MootProductIdentity.Settings.WriteError.self) {
                try MootProductIdentity.Settings.writeValues(["stats_store": "/z"], inSection: "daemon",
                                                             configurationDirectory: dir)
            }
            #expect(try Data(contentsOf: url) == vector.bytes, "\(vector.name): a refused write must leave the file unchanged")
        }
    }

    /// `removeValues` refuses every unreadable vector (U1-U7) with a `WriteError`
    /// and leaves the bytes unchanged. The key removed is one each vector holds,
    /// so the call would otherwise write.
    @Test func removeValues_refusesEveryUnreadableVectorAndLeavesItUntouched() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        for vector in unreadableVectors() {
            let dir = try scratch.makeDirectory()
            let url = dir.appendingPathComponent("config.json")
            try writeBytes(vector.bytes, to: dir)
            #expect(throws: MootProductIdentity.Settings.WriteError.self) {
                try MootProductIdentity.Settings.removeValues(["stats_store"], fromSection: "daemon",
                                                              configurationDirectory: dir)
            }
            #expect(try Data(contentsOf: url) == vector.bytes, "\(vector.name): a refused removal must leave the file unchanged")
        }
    }

    /// Both writers refuse readable text that is not a JSON object (B-14), text
    /// that is not JSON, and an empty or whitespace-only file, and leave each file
    /// unchanged.
    @Test func writers_refuseNonObjectAndBlankConfigAndLeaveItUntouched() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        for vector in nonObjectVectors() + notJSONVectors() + blankVectors() {
            let dir = try scratch.makeDirectory()
            let url = dir.appendingPathComponent("config.json")
            try writeBytes(vector.bytes, to: dir)
            #expect(throws: MootProductIdentity.Settings.WriteError.self) {
                try MootProductIdentity.Settings.writeValues(["judge_package": "/j"], inSection: "fact_extraction",
                                                             configurationDirectory: dir)
            }
            #expect(throws: MootProductIdentity.Settings.WriteError.self) {
                try MootProductIdentity.Settings.removeValues(["effort"], fromSection: "recall",
                                                              configurationDirectory: dir)
            }
            #expect(try Data(contentsOf: url) == vector.bytes, "\(vector.name): a refused write must leave the file unchanged")
        }
    }

    /// The exact reason each writer names for a refused file (SPEC B-19). The
    /// vectors and reasons are the Rust twin's: `writers_report_the_exact_reason_for_each_refused_input`
    /// in `rust/tests/integration/settings_tests.rs`. Each case is checked for both writers,
    /// and every refused file keeps its bytes.
    @Test func writers_reportTheExactReasonForEachRefusedInput() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let unreadable = "config.json is unreadable"
        let notAnObject = "config.json is not a JSON object"
        let u1 = try #require(unreadableVectors().first { $0.name.hasPrefix("U1 ") }).bytes
        let u2 = try #require(unreadableVectors().first { $0.name.hasPrefix("U2 ") }).bytes
        let cases: [(name: String, bytes: Data, reason: String)] = [
            ("U1 byte order mark", u1, unreadable),
            ("U2 repeated key", u2, unreadable),
            ("empty", Data(), unreadable),
            ("array", Data("[1,2]".utf8), notAnObject),
            ("non-object section", Data(#"{"fact_extraction":"text"}"#.utf8),
             "config.json fact_extraction is not a JSON object"),
        ]
        for testCase in cases {
            let dir = try scratch.makeDirectory()
            let url = dir.appendingPathComponent("config.json")
            try writeBytes(testCase.bytes, to: dir)
            #expect(refusalReason {
                try MootProductIdentity.Settings.writeValues(["gguf": "/m.gguf"], inSection: "fact_extraction",
                    configurationDirectory: dir)
            } == testCase.reason, "writeValues reason for \(testCase.name)")
            #expect(refusalReason {
                try MootProductIdentity.Settings.removeValues(["gguf"], fromSection: "fact_extraction",
                    configurationDirectory: dir)
            } == testCase.reason, "removeValues reason for \(testCase.name)")
            #expect(try Data(contentsOf: url) == testCase.bytes, "\(testCase.name): a refused file must keep its bytes")
        }
    }

    // MARK: Writes through symbolic links and permission bits (V1-V12)
    //
    // A write to config.json follows each symbolic link in the chain to the file it
    // names, replaces that file and never the link, keeps that file's permission bits,
    // and leaves no temporary entry behind. A dangling link is a missing file at the
    // path it names.
    //
    // The mode assertions are disabled for root, as the other permission tests are,
    // because POSIX permission checks do not bind root.

    /// A `config.json` that is a symbolic link, with the fixture's paths.
    private struct LinkedConfig {
        let configDir: URL
        let otherDir: URL
        let config: URL
        let target: URL
        /// The destination text stored in the link, exactly as written.
        let destination: String
    }

    /// Makes `dir/name` a symbolic link whose destination string is stored exactly as
    /// given, so a relative destination stays relative, as `ln -s` stores it.
    private func makeLink(in dir: URL, named name: String, to destination: String) throws {
        try FileManager.default.createSymbolicLink(
            atPath: dir.appendingPathComponent(name).path,
            withDestinationPath: destination
        )
    }

    /// Sets the permission bits of a regular file or a directory.
    private func setMode(_ mode: Int, _ path: String) throws {
        try FileManager.default.setAttributes([.posixPermissions: mode], ofItemAtPath: path)
    }

    /// True when `path` is itself a symbolic link. `attributesOfItem` reads the entry
    /// without following it (lstat), so a link reports as a link, not as its target.
    private func isSymbolicLink(_ path: String) -> Bool {
        guard let attributes = try? FileManager.default.attributesOfItem(atPath: path) else {
            return false
        }
        return (attributes[.type] as? FileAttributeType) == .typeSymbolicLink
    }

    /// The destination text stored in the link at `path`, or nil when `path` is not a link.
    private func linkDestination(_ path: String) -> String? {
        try? FileManager.default.destinationOfSymbolicLink(atPath: path)
    }

    /// The permission bits (`st_mode & 0o777`) of the entry at `path`, or nil. Called
    /// on regular files only: attributes of a link describe the link.
    private func permissionBits(_ path: String) -> Int? {
        guard let attributes = try? FileManager.default.attributesOfItem(atPath: path) else {
            return nil
        }
        return (attributes[.posixPermissions] as? NSNumber)?.intValue
    }

    /// The names in `dir`, sorted. A write that leaves a temporary sibling shows up
    /// here as an extra name. An unlistable directory yields an empty list, which
    /// fails every expectation that names an entry.
    private func entries(in dir: URL) -> [String] {
        ((try? FileManager.default.contentsOfDirectory(atPath: dir.path)) ?? []).sorted()
    }

    /// The top-level JSON object in the file at `url`, read through any links, or nil
    /// when the file is missing or is not an object.
    private func jsonRoot(in url: URL) -> [String: Any]? {
        guard let data = try? Data(contentsOf: url) else { return nil }
        return try? JSONSerialization.jsonObject(with: data) as? [String: Any]
    }

    /// The JSON object under `section` in the file at `url`, read through any links,
    /// or nil when the file or the section is missing or not an object.
    private func jsonSection(_ section: String, in url: URL) -> [String: Any]? {
        jsonRoot(in: url)?[section] as? [String: Any]
    }

    /// The string at `section.key` in the JSON file at `url`, read through any links,
    /// or nil when the file, the section or the key is missing or not of that type.
    private func jsonString(_ section: String, _ key: String, in url: URL) -> String? {
        jsonSection(section, in: url)?[key] as? String
    }

    /// A `config.json` that is a symbolic link to `target.json` in a second directory.
    /// `target.json` holds `contents` at mode 0600. The link is absolute, or relative
    /// (`../<second directory>/target.json`) when `relative` is true.
    private func linkedConfig(target contents: String, relative: Bool,
                              in scratch: ScratchDirectories) throws -> LinkedConfig {
        let configDir = try scratch.makeDirectory()
        let otherDir = try scratch.makeDirectory()
        let target = otherDir.appendingPathComponent("target.json")
        try Data(contents.utf8).write(to: target)
        try setMode(0o600, target.path)
        let destination = relative ? "../\(otherDir.lastPathComponent)/target.json" : target.path
        try makeLink(in: configDir, named: "config.json", to: destination)
        return LinkedConfig(
            configDir: configDir,
            otherDir: otherDir,
            config: configDir.appendingPathComponent("config.json"),
            target: target,
            destination: destination
        )
    }

    /// A `config.json` that is a symbolic link to `missing.json` in an existing
    /// directory. `missing.json` does not exist, so the link dangles.
    private func danglingConfig(in scratch: ScratchDirectories) throws -> LinkedConfig {
        let configDir = try scratch.makeDirectory()
        let otherDir = try scratch.makeDirectory()
        let target = otherDir.appendingPathComponent("missing.json")
        try makeLink(in: configDir, named: "config.json", to: target.path)
        return LinkedConfig(
            configDir: configDir,
            otherDir: otherDir,
            config: configDir.appendingPathComponent("config.json"),
            target: target,
            destination: target.path
        )
    }

    // MARK: V1-V4: regular files keep their mode

    /// V1: a regular 0600 `config.json` keeps mode 0600 through `writeValues`, and the
    /// written value is present. The write path gives the replacement the mode of the
    /// file it replaces, so this vector pins the behaviour the link vectors must keep.
    @Test(.enabled(if: getuid() != 0, "POSIX permissions do not bind root"))
    func v1_regular0600_writeValuesWritesTheValueAndKeepsMode() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        let config = dir.appendingPathComponent("config.json")
        try writeConfig("{}", to: dir)
        try setMode(0o600, config.path)

        let reason = refusalReason {
            try MootProductIdentity.Settings.writeValues(["gguf": "/m.gguf"], inSection: "fact_extraction",
                                                         configurationDirectory: dir)
        }
        #expect(reason == nil, "writeValues must succeed on a regular 0600 file: \(reason ?? "")")
        #expect(jsonString("fact_extraction", "gguf", in: config) == "/m.gguf",
                "the written value must be present in config.json")
        #expect(permissionBits(config.path) == 0o600, "a regular config.json must keep mode 0600")
    }

    /// V2: a regular 0640 `config.json` keeps mode 0640 through `writeValues`.
    @Test(.enabled(if: getuid() != 0, "POSIX permissions do not bind root"))
    func v2_regular0640_writeValuesKeepsMode() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        let config = dir.appendingPathComponent("config.json")
        try writeConfig("{}", to: dir)
        try setMode(0o640, config.path)

        let reason = refusalReason {
            try MootProductIdentity.Settings.writeValues(["gguf": "/m.gguf"], inSection: "fact_extraction",
                                                         configurationDirectory: dir)
        }
        #expect(reason == nil, "writeValues must succeed on a regular 0640 file: \(reason ?? "")")
        #expect(permissionBits(config.path) == 0o640, "a regular config.json must keep mode 0640")
    }

    /// V3: the seeder writes the default into a regular 0600 `config.json` that has no
    /// `daemon.stats_store`, and the file keeps mode 0600.
    @Test(.enabled(if: getuid() != 0, "POSIX permissions do not bind root"))
    func v3_regular0600_seederWritesTheDefaultAndKeepsMode() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        let config = dir.appendingPathComponent("config.json")
        try writeConfig(#"{"keep":1}"#, to: dir)
        try setMode(0o600, config.path)
        let defaultPath = dir.appendingPathComponent("moot-mgr/stats.sqlite").path

        let written = MootProductIdentity.Settings.seedDefaultsIfAbsent(
            defaultStatsStorePath: defaultPath,
            configurationDirectory: dir
        )

        #expect(written == true, "seedDefaultsIfAbsent must write into a readable object without stats_store")
        #expect(jsonString("daemon", "stats_store", in: config) == defaultPath,
                "daemon.stats_store must hold the seeded default")
        #expect(permissionBits(config.path) == 0o600, "a regular config.json must keep mode 0600")
    }

    /// V4: `removeValues` drops the key from a regular 0600 `config.json`, keeps its
    /// sibling key, and the file keeps mode 0600.
    @Test(.enabled(if: getuid() != 0, "POSIX permissions do not bind root"))
    func v4_regular0600_removeValuesDropsTheKeyAndKeepsMode() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        let config = dir.appendingPathComponent("config.json")
        try writeConfig(#"{"recall":{"effort":"high","keep":1}}"#, to: dir)
        try setMode(0o600, config.path)

        let reason = refusalReason {
            try MootProductIdentity.Settings.removeValues(["effort"], fromSection: "recall",
                                                          configurationDirectory: dir)
        }
        #expect(reason == nil, "removeValues must succeed on a regular 0600 file: \(reason ?? "")")
        let recall = jsonSection("recall", in: config)
        #expect(recall?["effort"] == nil, "the removed key must be gone")
        #expect(recall?["keep"] as? Int == 1, "the sibling key must be kept")
        #expect(permissionBits(config.path) == 0o600, "a regular config.json must keep mode 0600")
    }

    // MARK: V5-V9: writes go through an existing link to its target

    /// V5: `config.json` is an absolute symbolic link to `<other>/target.json`, a 0600
    /// file holding `{}`. `writeValues` writes the value into the target. The link stays
    /// a link with the same destination, the target keeps mode 0600, and neither
    /// directory holds a temporary entry afterwards.
    @Test(.enabled(if: getuid() != 0, "POSIX permissions do not bind root"))
    func v5_absoluteLink_writeValuesWritesThroughTheLink() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let fixture = try linkedConfig(target: "{}", relative: false, in: scratch)

        let reason = refusalReason {
            try MootProductIdentity.Settings.writeValues(["gguf": "/m.gguf"], inSection: "fact_extraction",
                                                         configurationDirectory: fixture.configDir)
        }
        #expect(reason == nil, "writeValues must write through an absolute link: \(reason ?? "")")
        #expect(isSymbolicLink(fixture.config.path), "config.json must still be a symbolic link")
        #expect(linkDestination(fixture.config.path) == fixture.destination,
                "the link's destination must be unchanged")
        #expect(jsonString("fact_extraction", "gguf", in: fixture.target) == "/m.gguf",
                "target.json must hold the new value")
        #expect(permissionBits(fixture.target.path) == 0o600, "target.json must keep mode 0600")
        #expect(entries(in: fixture.configDir) == ["config.json"],
                "no temporary entry may remain beside the link")
        #expect(entries(in: fixture.otherDir) == ["target.json"],
                "no temporary entry may remain beside the target")
    }

    /// V6: the same as V5, with a relative link (`../<other>/target.json`). The relative
    /// destination is resolved against the directory that holds the link.
    @Test(.enabled(if: getuid() != 0, "POSIX permissions do not bind root"))
    func v6_relativeLink_writeValuesWritesThroughTheLink() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let fixture = try linkedConfig(target: "{}", relative: true, in: scratch)

        let reason = refusalReason {
            try MootProductIdentity.Settings.writeValues(["gguf": "/m.gguf"], inSection: "fact_extraction",
                                                         configurationDirectory: fixture.configDir)
        }
        #expect(reason == nil, "writeValues must write through a relative link: \(reason ?? "")")
        #expect(isSymbolicLink(fixture.config.path), "config.json must still be a symbolic link")
        #expect(linkDestination(fixture.config.path) == fixture.destination,
                "the relative destination must be stored unchanged")
        #expect(jsonString("fact_extraction", "gguf", in: fixture.target) == "/m.gguf",
                "target.json must hold the new value")
        #expect(permissionBits(fixture.target.path) == 0o600, "target.json must keep mode 0600")
        #expect(entries(in: fixture.configDir) == ["config.json"],
                "no temporary entry may remain beside the link")
        #expect(entries(in: fixture.otherDir) == ["target.json"],
                "no temporary entry may remain beside the target")
    }

    /// V7: a chain of two links. `config.json` is an absolute link to `link2.json` in a
    /// second directory, and `link2.json` is a relative link to `target.json` in a third.
    /// `writeValues` writes into `target.json`. Both links stay links with their stored
    /// destinations, the target keeps mode 0600, and no directory holds a temporary entry.
    @Test(.enabled(if: getuid() != 0, "POSIX permissions do not bind root"))
    func v7_linkChain_writeValuesWritesThroughEveryLink() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let configDir = try scratch.makeDirectory()
        let linkDir = try scratch.makeDirectory()
        let targetDir = try scratch.makeDirectory()
        let config = configDir.appendingPathComponent("config.json")
        let link2 = linkDir.appendingPathComponent("link2.json")
        let target = targetDir.appendingPathComponent("target.json")
        try Data("{}".utf8).write(to: target)
        try setMode(0o600, target.path)
        // The relative destination is resolved against linkDir, where link2.json lives.
        let link2Destination = "../\(targetDir.lastPathComponent)/target.json"
        try makeLink(in: linkDir, named: "link2.json", to: link2Destination)
        try makeLink(in: configDir, named: "config.json", to: link2.path)

        let reason = refusalReason {
            try MootProductIdentity.Settings.writeValues(["gguf": "/m.gguf"], inSection: "fact_extraction",
                                                         configurationDirectory: configDir)
        }
        #expect(reason == nil, "writeValues must write through a two-link chain: \(reason ?? "")")
        #expect(isSymbolicLink(config.path), "config.json must still be a symbolic link")
        #expect(linkDestination(config.path) == link2.path, "config.json's destination must be unchanged")
        #expect(isSymbolicLink(link2.path), "link2.json must still be a symbolic link")
        #expect(linkDestination(link2.path) == link2Destination, "link2.json's destination must be unchanged")
        #expect(jsonString("fact_extraction", "gguf", in: target) == "/m.gguf",
                "target.json must hold the new value")
        #expect(permissionBits(target.path) == 0o600, "target.json must keep mode 0600")
        #expect(entries(in: configDir) == ["config.json"], "no temporary entry may remain beside config.json")
        #expect(entries(in: linkDir) == ["link2.json"], "no temporary entry may remain beside link2.json")
        #expect(entries(in: targetDir) == ["target.json"], "no temporary entry may remain beside target.json")
    }

    /// V8: the seeder writes `daemon.stats_store` through an absolute link. The link
    /// stays a link, the target holds the default, and the target keeps mode 0600.
    @Test(.enabled(if: getuid() != 0, "POSIX permissions do not bind root"))
    func v8_absoluteLink_seederWritesThroughTheLink() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let fixture = try linkedConfig(target: "{}", relative: false, in: scratch)
        let defaultPath = fixture.configDir.appendingPathComponent("moot-mgr/stats.sqlite").path

        let written = MootProductIdentity.Settings.seedDefaultsIfAbsent(
            defaultStatsStorePath: defaultPath,
            configurationDirectory: fixture.configDir
        )

        #expect(written == true, "seedDefaultsIfAbsent must write through an absolute link")
        #expect(isSymbolicLink(fixture.config.path), "config.json must still be a symbolic link")
        #expect(linkDestination(fixture.config.path) == fixture.destination,
                "the link's destination must be unchanged")
        #expect(jsonString("daemon", "stats_store", in: fixture.target) == defaultPath,
                "target.json must hold daemon.stats_store")
        #expect(permissionBits(fixture.target.path) == 0o600, "target.json must keep mode 0600")
        #expect(entries(in: fixture.configDir) == ["config.json"],
                "no temporary entry may remain beside the link")
        #expect(entries(in: fixture.otherDir) == ["target.json"],
                "no temporary entry may remain beside the target")
    }

    /// V9: `removeValues` removes the key from the target of an absolute link. The link
    /// stays a link, the sibling key is kept, and the target keeps mode 0600.
    @Test(.enabled(if: getuid() != 0, "POSIX permissions do not bind root"))
    func v9_absoluteLink_removeValuesRemovesTheKeyThroughTheLink() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let fixture = try linkedConfig(target: #"{"fact_extraction":{"gguf":"/g","judge":"on"}}"#,
                                       relative: false, in: scratch)

        let reason = refusalReason {
            try MootProductIdentity.Settings.removeValues(["judge"], fromSection: "fact_extraction",
                                                          configurationDirectory: fixture.configDir)
        }
        #expect(reason == nil, "removeValues must write through an absolute link: \(reason ?? "")")
        #expect(isSymbolicLink(fixture.config.path), "config.json must still be a symbolic link")
        #expect(linkDestination(fixture.config.path) == fixture.destination,
                "the link's destination must be unchanged")
        let fact = jsonSection("fact_extraction", in: fixture.target)
        #expect(fact?["judge"] == nil, "the removed key must be gone from target.json")
        #expect(fact?["gguf"] as? String == "/g", "the sibling key must be kept")
        #expect(permissionBits(fixture.target.path) == 0o600, "target.json must keep mode 0600")
        #expect(entries(in: fixture.configDir) == ["config.json"],
                "no temporary entry may remain beside the link")
        #expect(entries(in: fixture.otherDir) == ["target.json"],
                "no temporary entry may remain beside the target")
    }

    // MARK: V10-V11: a dangling link names the file a write creates

    /// V10 (writeValues): `config.json` is a link to `<other>/missing.json`, which does
    /// not exist. `writeValues` creates `missing.json` at the path the link names, holding
    /// the value, and the link stays a link. A dangling link has no bytes, and readers
    /// treat it as missing, so the writer treats it as a missing file at its target path.
    @Test func v10_danglingLink_writeValuesCreatesTheTargetAndKeepsTheLink() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let fixture = try danglingConfig(in: scratch)

        let reason = refusalReason {
            try MootProductIdentity.Settings.writeValues(["gguf": "/m.gguf"], inSection: "fact_extraction",
                                                         configurationDirectory: fixture.configDir)
        }
        #expect(reason == nil, "writeValues must create the missing target through a dangling link: \(reason ?? "")")
        #expect(isSymbolicLink(fixture.config.path), "config.json must still be a symbolic link")
        #expect(linkDestination(fixture.config.path) == fixture.destination,
                "the link's destination must be unchanged")
        #expect(jsonString("fact_extraction", "gguf", in: fixture.target) == "/m.gguf",
                "missing.json must be created holding the value")
        #expect(entries(in: fixture.configDir) == ["config.json"],
                "no temporary entry may remain beside the link")
        #expect(entries(in: fixture.otherDir) == ["missing.json"],
                "no temporary entry may remain beside the created target")
    }

    /// V10 (seeder): the seeder creates `missing.json` at the path a dangling link names,
    /// holding `daemon.stats_store`, and the link stays a link.
    @Test func v10_danglingLink_seederCreatesTheTargetAndKeepsTheLink() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let fixture = try danglingConfig(in: scratch)
        let defaultPath = fixture.configDir.appendingPathComponent("moot-mgr/stats.sqlite").path

        let written = MootProductIdentity.Settings.seedDefaultsIfAbsent(
            defaultStatsStorePath: defaultPath,
            configurationDirectory: fixture.configDir
        )

        #expect(written == true, "seedDefaultsIfAbsent must create the missing target through a dangling link")
        #expect(isSymbolicLink(fixture.config.path), "config.json must still be a symbolic link")
        #expect(linkDestination(fixture.config.path) == fixture.destination,
                "the link's destination must be unchanged")
        #expect(jsonString("daemon", "stats_store", in: fixture.target) == defaultPath,
                "missing.json must be created holding daemon.stats_store")
        #expect(entries(in: fixture.configDir) == ["config.json"],
                "no temporary entry may remain beside the link")
        #expect(entries(in: fixture.otherDir) == ["missing.json"],
                "no temporary entry may remain beside the created target")
    }

    /// V10 (removeValues): removing a key through a dangling link is a no-op. It
    /// succeeds, the link stays dangling, and `missing.json` is not created.
    @Test func v10_danglingLink_removeValuesIsANoOp() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let fixture = try danglingConfig(in: scratch)

        let reason = refusalReason {
            try MootProductIdentity.Settings.removeValues(["effort"], fromSection: "recall",
                                                          configurationDirectory: fixture.configDir)
        }
        #expect(reason == nil, "removeValues on a dangling link must succeed as a no-op: \(reason ?? "")")
        #expect(isSymbolicLink(fixture.config.path), "config.json must still be a symbolic link")
        #expect(linkDestination(fixture.config.path) == fixture.destination,
                "the link's destination must be unchanged")
        #expect(!FileManager.default.fileExists(atPath: fixture.target.path),
                "removeValues must not create the missing target")
        #expect(entries(in: fixture.otherDir) == [], "the target directory must stay empty")
        #expect(entries(in: fixture.configDir) == ["config.json"], "no temporary entry may remain")
    }

    /// V11: a dangling link to `<missing dir>/x.json`, where the directory does not
    /// exist. The write fails with the `config.json could not be written:` reason, the
    /// link is unchanged, the directory is not created, and no temporary entry remains.
    /// The seeder refuses the same way, and the resolved path's directory is not created.
    @Test func v11_danglingLinkIntoMissingDirectory_writeFailsAndLeavesTheLink() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let configDir = try scratch.makeDirectory()
        let config = configDir.appendingPathComponent("config.json")
        let missingDir = configDir.appendingPathComponent("absent", isDirectory: true)
        let target = missingDir.appendingPathComponent("x.json")
        try makeLink(in: configDir, named: "config.json", to: target.path)
        #expect(!FileManager.default.fileExists(atPath: missingDir.path),
                "precondition: the link's target directory must be absent")

        let reason = refusalReason {
            try MootProductIdentity.Settings.writeValues(["gguf": "/m.gguf"], inSection: "fact_extraction",
                                                         configurationDirectory: configDir)
        }
        #expect(reason != nil, "writeValues must fail when the link's target directory does not exist")
        #expect(reason?.hasPrefix("config.json could not be written: ") == true,
                "the failure must name the write, got: \(reason ?? "nil")")
        #expect(isSymbolicLink(config.path), "config.json must still be a symbolic link")
        #expect(linkDestination(config.path) == target.path, "the link's destination must be unchanged")
        #expect(!FileManager.default.fileExists(atPath: missingDir.path),
                "the link's target directory must not be created")
        #expect(entries(in: configDir) == ["config.json"], "no temporary entry may remain")

        let defaultPath = configDir.appendingPathComponent("moot-mgr/stats.sqlite").path
        let seeded = MootProductIdentity.Settings.seedDefaultsIfAbsent(
            defaultStatsStorePath: defaultPath,
            configurationDirectory: configDir
        )
        #expect(seeded == false, "seedDefaultsIfAbsent must refuse the same way")
        #expect(isSymbolicLink(config.path), "config.json must still be a symbolic link after the seeder")
        #expect(linkDestination(config.path) == target.path,
                "the link's destination must be unchanged after the seeder")
        #expect(!FileManager.default.fileExists(atPath: missingDir.path),
                "the link's target directory must still be absent after the seeder")
        #expect(entries(in: configDir) == ["config.json"], "no temporary entry may remain after the seeder")
    }

    // MARK: V12: a failed write through a link leaves the target and the link alone

    /// V12: `config.json` is an absolute link to `target.json` in a directory set to
    /// mode 0555, so no temporary file can be created beside the target. `writeValues`
    /// fails with the `config.json could not be written:` reason. The target keeps its
    /// bytes, the link stays a link, and neither directory holds a temporary entry.
    /// The read-only directory is restored to 0755 on every exit path so it can be deleted.
    @Test(.enabled(if: getuid() != 0, "POSIX permissions do not bind root"))
    func v12_failedWriteThroughLink_keepsTheTargetBytesAndTheLink() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let configDir = try scratch.makeDirectory()
        let targetDir = try scratch.makeDirectory()
        let config = configDir.appendingPathComponent("config.json")
        let target = targetDir.appendingPathComponent("target.json")
        let original = Data(#"{"keep":1}"#.utf8)
        try original.write(to: target)
        try setMode(0o644, target.path)
        try makeLink(in: configDir, named: "config.json", to: target.path)
        try setMode(0o555, targetDir.path)
        defer { try? setMode(0o755, targetDir.path) }

        let reason = refusalReason {
            try MootProductIdentity.Settings.writeValues(["gguf": "/m.gguf"], inSection: "fact_extraction",
                                                         configurationDirectory: configDir)
        }
        #expect(reason != nil, "writeValues must fail when the target directory is read-only")
        #expect(reason?.hasPrefix("config.json could not be written: ") == true,
                "the failure must name the write, got: \(reason ?? "nil")")
        #expect((try? Data(contentsOf: target)) == original, "a failed write must leave the target bytes unchanged")
        #expect(isSymbolicLink(config.path), "config.json must still be a symbolic link")
        #expect(linkDestination(config.path) == target.path, "the link's destination must be unchanged")
        #expect(entries(in: targetDir) == ["target.json"], "no temporary entry may remain beside the target")
        #expect(entries(in: configDir) == ["config.json"], "no temporary entry may remain beside the link")
    }

    // MARK: V13-V16: a 33-link chain the write path accepts (V15), and refused loops, a 41-link chain and a directory destination
    //
    // A write resolves the link chain to the file it names before it reads or writes.
    // The chain is refused when it loops, when it holds more than 40 links, or when it
    // ends at a directory, since no writable file is named. For a refused chain the
    // seeder returns false; the writers throw a WriteError whose reason begins
    // "config.json could not be written: " (or is "config.json is unreadable" for a
    // directory). For a refused chain every link and every file keeps its bytes and its
    // destination, and no temporary entry is left behind.
    //
    // The kernel has a read limit on a long link chain, below the 40-hop cap, so the
    // 33-link chain (V15) reads as missing unless the write path resolves the chain itself.
    // The 40-link limit is the write path's own hop cap; the 41-link chain (V14) is one
    // link past it.

    /// Symbolic links in one directory, with the table of "name -> destination" lines
    /// they were built with. `expected` is compared against `linkTable` after a write.
    private struct LinkSet {
        let dir: URL
        /// The link names, in chain order. The first is `config.json`.
        let names: [String]
        /// One "name -> destination" line per link, as built.
        let expected: [String]
    }

    /// Creates `dir/names[i]` as a symbolic link storing `destinations[i]`, exactly as
    /// given (a relative destination is resolved against `dir`, as `ln -s` stores it).
    private func makeLinks(in dir: URL, names: [String], destinations: [String]) throws -> LinkSet {
        for (name, destination) in zip(names, destinations) {
            try makeLink(in: dir, named: name, to: destination)
        }
        return LinkSet(dir: dir, names: names,
                       expected: zip(names, destinations).map { "\($0) -> \($1)" })
    }

    /// Creates a chain in `dir`: `names[i]` links to `names[i + 1]` by a relative name
    /// (resolved against `dir`), and the last name links to `target` by its absolute path.
    private func makeChain(in dir: URL, names: [String], target: URL) throws -> LinkSet {
        let destinations = names.indices.map { index in
            index + 1 < names.count ? names[index + 1] : target.path
        }
        return try makeLinks(in: dir, names: names, destinations: destinations)
    }

    /// The current state of each link in `set`, as "name -> destination", or
    /// "name -> not a link" for an entry that is not a symbolic link. Equal to
    /// `set.expected` exactly when no link was replaced, retargeted, or removed.
    private func linkTable(_ set: LinkSet) -> [String] {
        set.names.map { name in
            "\(name) -> \(linkDestination(set.dir.appendingPathComponent(name).path) ?? "not a link")"
        }
    }

    /// A two-link loop in a new directory: `config.json` links to `loopb` and `loopb`
    /// links back to `config.json`. Neither link reaches a file.
    private func loopLinks(in scratch: ScratchDirectories) throws -> LinkSet {
        let dir = try scratch.makeDirectory()
        return try makeLinks(in: dir, names: ["config.json", "loopb"], destinations: ["loopb", "config.json"])
    }

    /// A chain of `links` symbolic links in a new directory: `config.json`, then `l1`
    /// through `l(links - 1)`. The last link names `target.json`, which is created in a
    /// second new directory holding `targetJSON`.
    private func longChain(links: Int, targetJSON: String,
                           in scratch: ScratchDirectories) throws -> (set: LinkSet, target: URL) {
        let configDir = try scratch.makeDirectory()
        let targetDir = try scratch.makeDirectory()
        let target = targetDir.appendingPathComponent("target.json")
        try Data(targetJSON.utf8).write(to: target)
        let names = ["config.json"] + (1..<links).map { "l\($0)" }
        let set = try makeChain(in: configDir, names: names, target: target)
        return (set, target)
    }

    /// A `config.json` that links to a directory `cfg` in a second directory. `cfg`
    /// holds `inner.txt` with the bytes "kept". The link names no file.
    private func directoryLink(in scratch: ScratchDirectories)
        throws -> (set: LinkSet, directory: URL, inner: URL) {
        let configDir = try scratch.makeDirectory()
        let otherDir = try scratch.makeDirectory()
        let directory = otherDir.appendingPathComponent("cfg", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        let inner = directory.appendingPathComponent("inner.txt")
        try Data("kept".utf8).write(to: inner)
        let set = try makeLinks(in: configDir, names: ["config.json"], destinations: [directory.path])
        return (set, directory, inner)
    }

    /// V13 (seeder): the two links form a loop, so the chain never reaches a file. The
    /// seeder returns false, both links keep their destinations, and the directory holds
    /// only the two links.
    @Test func v13_twoLinkLoop_seederRefusesAndLeavesTheLinks() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let set = try loopLinks(in: scratch)
        let defaultPath = set.dir.appendingPathComponent("moot-mgr/stats.sqlite").path

        let written = MootProductIdentity.Settings.seedDefaultsIfAbsent(
            defaultStatsStorePath: defaultPath,
            configurationDirectory: set.dir
        )

        #expect(written == false, "seedDefaultsIfAbsent must refuse a two-link loop")
        #expect(linkTable(set) == set.expected, "both links of the loop must keep their destinations")
        #expect(entries(in: set.dir) == set.names.sorted(), "no temporary entry may remain beside the links")
    }

    /// V13 (writeValues): the chain loops, so the write fails with the
    /// `config.json could not be written:` reason and both links keep their destinations.
    @Test func v13_twoLinkLoop_writeValuesFailsAndLeavesTheLinks() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let set = try loopLinks(in: scratch)

        let reason = refusalReason {
            try MootProductIdentity.Settings.writeValues(["gguf": "/m.gguf"], inSection: "fact_extraction",
                                                         configurationDirectory: set.dir)
        }
        #expect(reason?.hasPrefix("config.json could not be written: ") == true,
                "the failure must name the write, got: \(reason ?? "nil")")
        #expect(linkTable(set) == set.expected, "both links of the loop must keep their destinations")
        #expect(entries(in: set.dir) == set.names.sorted(), "no temporary entry may remain beside the links")
    }

    /// V13 (removeValues): the same refusal as writeValues. The key is absent from the
    /// directory, so a no-op would pass silently; the failure must be reported instead.
    @Test func v13_twoLinkLoop_removeValuesFailsAndLeavesTheLinks() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let set = try loopLinks(in: scratch)

        let reason = refusalReason {
            try MootProductIdentity.Settings.removeValues(["effort"], fromSection: "recall",
                                                          configurationDirectory: set.dir)
        }
        #expect(reason?.hasPrefix("config.json could not be written: ") == true,
                "the failure must name the write, got: \(reason ?? "nil")")
        #expect(linkTable(set) == set.expected, "both links of the loop must keep their destinations")
        #expect(entries(in: set.dir) == set.names.sorted(), "no temporary entry may remain beside the links")
    }

    /// V14 (seeder): the chain holds 41 links, one more than the write path follows. The
    /// seeder returns false, `target.json` keeps its bytes, every link keeps its
    /// destination, and no temporary entry remains in either directory.
    @Test func v14_fortyOneLinkChain_seederRefusesAndLeavesTheChain() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let targetJSON = #"{"keep":"1"}"#
        let (set, target) = try longChain(links: 41, targetJSON: targetJSON, in: scratch)
        let defaultPath = set.dir.appendingPathComponent("moot-mgr/stats.sqlite").path

        let written = MootProductIdentity.Settings.seedDefaultsIfAbsent(
            defaultStatsStorePath: defaultPath,
            configurationDirectory: set.dir
        )

        #expect(written == false, "seedDefaultsIfAbsent must refuse a chain of 41 links")
        #expect(try Data(contentsOf: target) == Data(targetJSON.utf8), "target.json must keep its bytes")
        #expect(linkTable(set) == set.expected, "every link must keep its destination")
        #expect(entries(in: set.dir) == set.names.sorted(), "no temporary entry may remain beside the links")
        #expect(entries(in: target.deletingLastPathComponent()) == ["target.json"],
                "no temporary entry may remain beside the target")
    }

    /// V14 (writeValues): the 41-link chain is refused with the `config.json could not be
    /// written:` reason. The target keeps its bytes and every link keeps its destination.
    @Test func v14_fortyOneLinkChain_writeValuesFailsAndLeavesTheChain() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let targetJSON = #"{"keep":"1"}"#
        let (set, target) = try longChain(links: 41, targetJSON: targetJSON, in: scratch)

        let reason = refusalReason {
            try MootProductIdentity.Settings.writeValues(["gguf": "/m.gguf"], inSection: "fact_extraction",
                                                         configurationDirectory: set.dir)
        }
        #expect(reason?.hasPrefix("config.json could not be written: ") == true,
                "the failure must name the write, got: \(reason ?? "nil")")
        #expect(try Data(contentsOf: target) == Data(targetJSON.utf8), "target.json must keep its bytes")
        #expect(linkTable(set) == set.expected, "every link must keep its destination")
        #expect(entries(in: set.dir) == set.names.sorted(), "no temporary entry may remain beside the links")
        #expect(entries(in: target.deletingLastPathComponent()) == ["target.json"],
                "no temporary entry may remain beside the target")
    }

    /// V14 (removeValues): a removal of a key that is absent from the target must still
    /// report the refusal. A no-op here would be a silent success on a chain the write path
    /// cannot follow.
    @Test func v14_fortyOneLinkChain_removeValuesFailsAndLeavesTheChain() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let targetJSON = #"{"keep":"1"}"#
        let (set, target) = try longChain(links: 41, targetJSON: targetJSON, in: scratch)

        let reason = refusalReason {
            try MootProductIdentity.Settings.removeValues(["effort"], fromSection: "recall",
                                                          configurationDirectory: set.dir)
        }
        #expect(reason?.hasPrefix("config.json could not be written: ") == true,
                "the failure must name the write, got: \(reason ?? "nil")")
        #expect(try Data(contentsOf: target) == Data(targetJSON.utf8), "target.json must keep its bytes")
        #expect(linkTable(set) == set.expected, "every link must keep its destination")
        #expect(entries(in: set.dir) == set.names.sorted(), "no temporary entry may remain beside the links")
        #expect(entries(in: target.deletingLastPathComponent()) == ["target.json"],
                "no temporary entry may remain beside the target")
    }

    /// V15 (writeValues): the chain holds 33 links, longer than the kernel follows on a read,
    /// and within the write path's 40-link limit. The write must resolve the chain to
    /// `target.json` and merge into it: the new key is present, and the target's other
    /// keys are kept. Every link keeps its destination.
    @Test func v15_thirtyThreeLinkChain_writeValuesMergesIntoTheTarget() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let targetJSON = #"{"daemon":{"other":"x"},"keep":"1"}"#
        let (set, target) = try longChain(links: 33, targetJSON: targetJSON, in: scratch)

        let reason = refusalReason {
            try MootProductIdentity.Settings.writeValues(["gguf": "/m.gguf"], inSection: "fact_extraction",
                                                         configurationDirectory: set.dir)
        }
        #expect(reason == nil, "writeValues must write through a 33-link chain: \(reason ?? "")")
        #expect(jsonString("fact_extraction", "gguf", in: target) == "/m.gguf",
                "target.json must hold the new key")
        #expect(jsonString("daemon", "other", in: target) == "x", "target.json must keep daemon.other")
        #expect(jsonRoot(in: target)?["keep"] as? String == "1", "target.json must keep the top-level key 'keep'")
        #expect(linkTable(set) == set.expected, "every link must keep its destination")
        #expect(entries(in: target.deletingLastPathComponent()) == ["target.json"],
                "no temporary entry may remain beside the target")
    }

    /// V15 (seeder): the seeder adds `daemon.stats_store` to the target at the end of the
    /// 33-link chain. The target keeps `daemon.other` and the top-level `keep`, and every
    /// link keeps its destination.
    @Test func v15_thirtyThreeLinkChain_seederAddsTheStatsStoreToTheTarget() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let targetJSON = #"{"daemon":{"other":"x"},"keep":"1"}"#
        let (set, target) = try longChain(links: 33, targetJSON: targetJSON, in: scratch)
        let defaultPath = set.dir.appendingPathComponent("moot-mgr/stats.sqlite").path

        let written = MootProductIdentity.Settings.seedDefaultsIfAbsent(
            defaultStatsStorePath: defaultPath,
            configurationDirectory: set.dir
        )

        #expect(written == true, "seedDefaultsIfAbsent must write through a 33-link chain")
        #expect(jsonString("daemon", "stats_store", in: target) == defaultPath,
                "target.json must hold daemon.stats_store")
        #expect(jsonString("daemon", "other", in: target) == "x", "target.json must keep daemon.other")
        #expect(jsonRoot(in: target)?["keep"] as? String == "1", "target.json must keep the top-level key 'keep'")
        #expect(linkTable(set) == set.expected, "every link must keep its destination")
        #expect(entries(in: target.deletingLastPathComponent()) == ["target.json"],
                "no temporary entry may remain beside the target")
    }

    /// V15 (removeValues): removing `daemon.other` through the 33-link chain removes that
    /// key from the target and keeps the top-level `keep`. Every link keeps its destination.
    @Test func v15_thirtyThreeLinkChain_removeValuesRemovesTheKeyInTheTarget() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let targetJSON = #"{"daemon":{"other":"x"},"keep":"1"}"#
        let (set, target) = try longChain(links: 33, targetJSON: targetJSON, in: scratch)

        let reason = refusalReason {
            try MootProductIdentity.Settings.removeValues(["other"], fromSection: "daemon",
                                                          configurationDirectory: set.dir)
        }
        #expect(reason == nil, "removeValues must write through a 33-link chain: \(reason ?? "")")
        #expect(jsonSection("daemon", in: target)?["other"] == nil, "the removed key must be gone from target.json")
        #expect(jsonRoot(in: target)?["keep"] as? String == "1", "target.json must keep the top-level key 'keep'")
        #expect(linkTable(set) == set.expected, "every link must keep its destination")
        #expect(entries(in: target.deletingLastPathComponent()) == ["target.json"],
                "no temporary entry may remain beside the target")
    }

    /// V16 (seeder): `config.json` links to a directory. The seeder returns false, the link
    /// keeps its destination, the directory keeps its contents, and no temporary entry
    /// appears beside the link or the directory.
    @Test func v16_linkToDirectory_seederRefusesAndLeavesTheDirectory() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let fixture = try directoryLink(in: scratch)
        let defaultPath = fixture.set.dir.appendingPathComponent("moot-mgr/stats.sqlite").path

        let written = MootProductIdentity.Settings.seedDefaultsIfAbsent(
            defaultStatsStorePath: defaultPath,
            configurationDirectory: fixture.set.dir
        )

        #expect(written == false, "seedDefaultsIfAbsent must refuse a config.json that links to a directory")
        #expect(linkTable(fixture.set) == fixture.set.expected, "the link must keep its destination")
        #expect(entries(in: fixture.directory) == ["inner.txt"], "the linked directory must keep its contents")
        #expect(try Data(contentsOf: fixture.inner) == Data("kept".utf8), "inner.txt must keep its bytes")
        #expect(entries(in: fixture.directory.deletingLastPathComponent()) == ["cfg"],
                "no temporary entry may remain beside the directory")
        #expect(entries(in: fixture.set.dir) == ["config.json"], "no temporary entry may remain beside the link")
    }

    /// V16 (writeValues): a link to a directory names no file, so writeValues throws
    /// `config.json is unreadable`. The link, the directory and its contents are unchanged.
    @Test func v16_linkToDirectory_writeValuesRefusesAndLeavesTheDirectory() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let fixture = try directoryLink(in: scratch)

        let reason = refusalReason {
            try MootProductIdentity.Settings.writeValues(["gguf": "/m.gguf"], inSection: "fact_extraction",
                                                         configurationDirectory: fixture.set.dir)
        }
        #expect(reason == "config.json is unreadable", "a link to a directory must be refused, got: \(reason ?? "nil")")
        #expect(linkTable(fixture.set) == fixture.set.expected, "the link must keep its destination")
        #expect(entries(in: fixture.directory) == ["inner.txt"], "the linked directory must keep its contents")
        #expect(try Data(contentsOf: fixture.inner) == Data("kept".utf8), "inner.txt must keep its bytes")
        #expect(entries(in: fixture.directory.deletingLastPathComponent()) == ["cfg"],
                "no temporary entry may remain beside the directory")
        #expect(entries(in: fixture.set.dir) == ["config.json"], "no temporary entry may remain beside the link")
    }

    /// V16 (removeValues): the same refusal as writeValues, for a removal.
    @Test func v16_linkToDirectory_removeValuesRefusesAndLeavesTheDirectory() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let fixture = try directoryLink(in: scratch)

        let reason = refusalReason {
            try MootProductIdentity.Settings.removeValues(["effort"], fromSection: "recall",
                                                          configurationDirectory: fixture.set.dir)
        }
        #expect(reason == "config.json is unreadable", "a link to a directory must be refused, got: \(reason ?? "nil")")
        #expect(linkTable(fixture.set) == fixture.set.expected, "the link must keep its destination")
        #expect(entries(in: fixture.directory) == ["inner.txt"], "the linked directory must keep its contents")
        #expect(try Data(contentsOf: fixture.inner) == Data("kept".utf8), "inner.txt must keep its bytes")
        #expect(entries(in: fixture.directory.deletingLastPathComponent()) == ["cfg"],
                "no temporary entry may remain beside the directory")
        #expect(entries(in: fixture.set.dir) == ["config.json"], "no temporary entry may remain beside the link")
    }

    // MARK: V17-V18: a removal the writer cannot reach, and a path through a file
    //
    // A removal names one config.json and must either change it or say why it could not.
    // Two shapes leave the writer unable to reach that file at all: the config directory
    // cannot be searched (EACCES), so the file cannot be opened, or a path component is a
    // regular file (ENOTDIR), so no file can exist beneath it. Neither is a missing file.
    // A missing file is a no-op, as V10 and the empty-directory vector show. Here the
    // writer throws a WriteError whose reason begins "config.json could not be written: ",
    // and every file and link keeps its bytes and its destination.
    //
    // V17 is disabled for root, as the other permission tests are, because POSIX
    // permission checks do not bind root. V18 needs no guard: a regular file in place of
    // a directory fails the same way for root.

    /// V17: `config.json` sits in a directory set to mode 0000, so the directory cannot
    /// be searched and the file cannot be opened. `removeValues` throws the
    /// `config.json could not be written:` reason, and the file keeps its bytes. The
    /// directory is restored to 0700 before the bytes are read back, and on every exit
    /// path so it can be deleted.
    @Test(.enabled(if: getuid() != 0, "POSIX permissions do not bind root"))
    func v17_unsearchableConfigDirectory_removeValuesFailsAndLeavesTheFile() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let configDir = try scratch.makeDirectory()
        let config = configDir.appendingPathComponent("config.json")
        let original = Data(#"{"daemon":{"other":"y","stats_store":"/s"}}"#.utf8)
        try original.write(to: config)
        try setMode(0o000, configDir.path)
        defer { try? setMode(0o700, configDir.path) }

        let reason = refusalReason {
            try MootProductIdentity.Settings.removeValues(["other"], fromSection: "daemon",
                                                          configurationDirectory: configDir)
        }
        #expect(reason?.hasPrefix("config.json could not be written:") == true,
                "removeValues must throw a WriteError that names the write, got: \(reason ?? "nil")")
        try setMode(0o700, configDir.path)
        #expect((try? Data(contentsOf: config)) == original,
                "a refused removal must leave config.json's bytes unchanged")
    }

    /// V18: `configurationDirectory` names a regular file, so no `config.json` can exist
    /// beneath it. `removeValues` throws the `config.json could not be written:` reason,
    /// and the file keeps its bytes.
    @Test func v18_configDirectoryIsAFile_removeValuesFailsAndLeavesTheFile() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let base = try scratch.makeDirectory()
        let plain = base.appendingPathComponent("plain")
        let original = Data("plain bytes".utf8)
        try original.write(to: plain)

        let reason = refusalReason {
            try MootProductIdentity.Settings.removeValues(["other"], fromSection: "daemon",
                                                          configurationDirectory: plain)
        }
        #expect(reason?.hasPrefix("config.json could not be written:") == true,
                "removeValues must throw a WriteError that names the write, got: \(reason ?? "nil")")
        #expect((try? Data(contentsOf: plain)) == original,
                "the file named as the configuration directory must keep its bytes")
    }

    /// V18 (link): `config.json` is an absolute link to `plain/target.json`, and `plain`
    /// is a regular file, so the link's destination runs through a file. `removeValues`
    /// throws the `config.json could not be written:` reason. The link keeps its
    /// destination, and `plain` keeps its bytes.
    @Test func v18_linkThroughAFile_removeValuesFailsAndLeavesTheLink() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let base = try scratch.makeDirectory()
        let configDir = base.appendingPathComponent("conf", isDirectory: true)
        try FileManager.default.createDirectory(at: configDir, withIntermediateDirectories: true)
        let plain = base.appendingPathComponent("plain")
        let original = Data("plain bytes".utf8)
        try original.write(to: plain)
        let destination = plain.appendingPathComponent("target.json").path
        try makeLink(in: configDir, named: "config.json", to: destination)
        let config = configDir.appendingPathComponent("config.json")

        let reason = refusalReason {
            try MootProductIdentity.Settings.removeValues(["other"], fromSection: "daemon",
                                                          configurationDirectory: configDir)
        }
        #expect(reason?.hasPrefix("config.json could not be written:") == true,
                "removeValues must throw a WriteError that names the write, got: \(reason ?? "nil")")
        #expect(isSymbolicLink(config.path), "config.json must still be a symbolic link")
        #expect(linkDestination(config.path) == destination, "the link's destination must be unchanged")
        #expect((try? Data(contentsOf: plain)) == original,
                "the file the link runs through must keep its bytes")
    }

    // MARK: R-236: the recall signal log keys (`signal_log`, `signal_log_run`)

    /// Both top-level keys are returned verbatim when each holds a non-empty string.
    @Test func signalLogKeys_wellFormedFile_readBothKeys() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        try writeConfig(#"{"signal_log":"/tmp/recall-signal.jsonl","signal_log_run":"run-7"}"#, to: dir)
        let settings = MootProductIdentity.Settings.load(configurationDirectory: dir)
        #expect(optionalStringProperty("signalLog", of: settings) == .some("/tmp/recall-signal.jsonl"),
                "top-level signal_log must be returned verbatim when present")
        #expect(optionalStringProperty("signalLogRun", of: settings) == .some("run-7"),
                "top-level signal_log_run must be returned verbatim when present")
    }

    /// An empty string in either key is treated as absent, as the other string keys are.
    @Test func signalLogKeys_emptyString_readAsAbsent() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        try writeConfig(#"{"signal_log":"","signal_log_run":""}"#, to: dir)
        let settings = MootProductIdentity.Settings.load(configurationDirectory: dir)
        #expect(optionalStringProperty("signalLog", of: settings) == .some(nil),
                "an empty signal_log must be treated as absent")
        #expect(optionalStringProperty("signalLogRun", of: settings) == .some(nil),
                "an empty signal_log_run must be treated as absent")
    }

    /// A file with no keys, and a file that holds only an unrelated key, both read as nil.
    @Test func signalLogKeys_absent_readAsAbsent() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        try writeConfig(#"{}"#, to: dir)
        let empty = MootProductIdentity.Settings.load(configurationDirectory: dir)
        #expect(optionalStringProperty("signalLog", of: empty) == .some(nil),
                "an absent signal_log must yield nil")
        #expect(optionalStringProperty("signalLogRun", of: empty) == .some(nil),
                "an absent signal_log_run must yield nil")
        try writeConfig(#"{"daemon":{"stats_store":"/tmp/stats.sqlite"}}"#, to: dir)
        let other = MootProductIdentity.Settings.load(configurationDirectory: dir)
        #expect(optionalStringProperty("signalLog", of: other) == .some(nil),
                "a file without signal_log must yield nil")
        #expect(optionalStringProperty("signalLogRun", of: other) == .some(nil),
                "a file without signal_log_run must yield nil")
    }

    /// A key that holds a number or a Bool is not a string, so it reads as absent.
    @Test func signalLogKeys_nonString_readAsAbsent() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        try writeConfig(#"{"signal_log":42,"signal_log_run":true}"#, to: dir)
        let settings = MootProductIdentity.Settings.load(configurationDirectory: dir)
        #expect(optionalStringProperty("signalLog", of: settings) == .some(nil),
                "a non-string signal_log must yield nil")
        #expect(optionalStringProperty("signalLogRun", of: settings) == .some(nil),
                "a non-string signal_log_run must yield nil")
    }

    /// A leading UTF-8 byte order mark fails the readability rule (B-8a). The file is then
    /// read as defaults, so neither key is read, though the object after the mark is well formed.
    @Test func signalLogKeys_bomFile_readAsAbsent() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        let objectText = #"{"signal_log":"/tmp/recall-signal.jsonl","signal_log_run":"run-7"}"#
        let bom = Data([0xEF, 0xBB, 0xBF]) + Data(objectText.utf8)
        try writeBytes(bom, to: dir)
        let settings = MootProductIdentity.Settings.load(configurationDirectory: dir)
        #expect(optionalStringProperty("signalLog", of: settings) == .some(nil),
                "a byte-order-marked config.json must not yield signal_log (B-8a)")
        #expect(optionalStringProperty("signalLogRun", of: settings) == .some(nil),
                "a byte-order-marked config.json must not yield signal_log_run (B-8a)")
    }

    /// The value of the stored `String?` property named `label` on a loaded `Settings`,
    /// found by reflection. The outer optional is nil when `Settings` has no stored
    /// property of that name and type; otherwise it wraps the property's value, so
    /// `.some(nil)` means the property exists and holds nil. The R-236 cases read the
    /// signal-log properties through this rather than by member name, so a `Settings`
    /// without them still compiles here and fails these cases at their assertions.
    private func optionalStringProperty(_ label: String,
                                        of settings: MootProductIdentity.Settings) -> String?? {
        guard let child = Mirror(reflecting: settings).children.first(where: { $0.label == label }),
              type(of: child.value) == Optional<String>.self else { return nil }
        return .some(child.value as? String)
    }
}
