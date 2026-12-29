// SignalLogBuilderTests.swift
//
// Tests for serve's composition of EncoderSettings.settingsDirectory(of:) with
// SignalLogBuilder.target(settingsDirectory:) to read the recall signal log keys
// (`signal_log`, `signal_log_run`) in config.json (R-236). DEVELOPER MODE: the whole
// file compiles only under MOOTX01_DEVELOPER (the package trait `Developer`), as
// SignalLogBuilder.swift does.
//
// Each test writes its own config.json into a fresh temporary directory that is
// removed when the test ends. The byte-order-mark fixture follows the B-8a
// precedent in packages/libs/MootProductIdentity SettingsTests.
//
// Vectors:
//   V1  a config.json with a leading UTF-8 BOM fails B-8a in Settings.load,
//       so target returns nil.
//   V2  the same object without the BOM configures the path and the run id.
//   V3  an estate directory (not the product configuration directory) holding only
//       `signal_log` configures the path, with a nil run id.
//   V4  a directory with no config.json configures no signal log.
//   V5  EncoderSettings.settingsDirectory(of:) feeds target the product settings
//       for a registered estate, ignoring the different value in its directory.
//   V6  the same serve composition feeds target a transient estate's own settings,
//       ignoring the different value in the product configuration directory.

#if MOOTX01_DEVELOPER
import Foundation
@_spi(Testing) import GeniusLocusKit
import Testing
@testable import MootFactExtractorActivation

@Suite("Recall signal log target (R-236)")
struct SignalLogBuilderTests {
    /// A fresh, empty directory under the system temporary directory, unique to one test.
    static func makeScratchDirectory() throws -> URL {
        let directory = FileManager.default.temporaryDirectory
            .appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        return directory
    }

    @Test("V1: a config.json with a leading UTF-8 BOM fails B-8a and configures no signal log")
    func bomFileConfiguresNoSignalLog() throws {
        let directory = try Self.makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: directory) }
        let objectText = Data(#"{"signal_log":"/tmp/recall-signal.jsonl","signal_log_run":"run-7"}"#.utf8)
        try (Data([0xEF, 0xBB, 0xBF]) + objectText).write(to: directory.appendingPathComponent("config.json"))
        #expect(SignalLogBuilder.target(settingsDirectory: directory) == nil,
                "a file failing B-8a (leading BOM) must configure no signal log (R-236)")
    }

    @Test("V2: the same object without a BOM configures the path and the run id")
    func plainFileConfiguresSignalLogAndRun() throws {
        let directory = try Self.makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: directory) }
        try Data(#"{"signal_log":"/tmp/recall-signal.jsonl","signal_log_run":"run-7"}"#.utf8)
            .write(to: directory.appendingPathComponent("config.json"))
        let target = try #require(SignalLogBuilder.target(settingsDirectory: directory),
                                  "a well-formed config.json with signal_log must configure a signal log")
        #expect(target.path == "/tmp/recall-signal.jsonl")
        #expect(target.runID == "run-7")
    }

    @Test("V3: an estate directory holding only signal_log configures the path, with no run id")
    func estateDirectoryWithoutRunConfiguresPathOnly() throws {
        let estateDirectory = try Self.makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: estateDirectory) }
        try Data(#"{"signal_log":"/tmp/estate-signal.jsonl"}"#.utf8)
            .write(to: estateDirectory.appendingPathComponent("config.json"))
        let target = try #require(SignalLogBuilder.target(settingsDirectory: estateDirectory),
                                  "an estate directory with signal_log must configure a signal log")
        #expect(target.path == "/tmp/estate-signal.jsonl")
        #expect(target.runID == nil)
    }

    @Test("V4: a directory with no config.json configures no signal log")
    func missingConfigFileConfiguresNoSignalLog() throws {
        let directory = try Self.makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: directory) }
        #expect(SignalLogBuilder.target(settingsDirectory: directory) == nil,
                "a directory without config.json must configure no signal log")
    }

    @Test("V5: a registered estate reads the product configuration directory, not its own")
    func registeredEstateReadsProductConfigurationDirectory() throws {
        let configurationDirectory = try Self.makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: configurationDirectory) }
        let estateDirectory = try Self.makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: estateDirectory) }
        try Data(#"{"signal_log":"/tmp/product-signal.jsonl"}"#.utf8)
            .write(to: configurationDirectory.appendingPathComponent("config.json"))
        try Data(#"{"signal_log":"/tmp/estate-signal.jsonl"}"#.utf8)
            .write(to: estateDirectory.appendingPathComponent("config.json"))
        let record = EstateRecord(name: "registered", directory: estateDirectory, kind: .registered)

        EstateCatalog.$scopedConfigurationDirectory.withValue(configurationDirectory) {
            let target = SignalLogBuilder.target(settingsDirectory: EncoderSettings.settingsDirectory(of: record))
            #expect(target?.path == "/tmp/product-signal.jsonl")
        }
    }

    @Test("V6: a transient estate reads its own directory, not the product configuration directory")
    func transientEstateReadsOwnDirectory() throws {
        let configurationDirectory = try Self.makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: configurationDirectory) }
        let estateDirectory = try Self.makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: estateDirectory) }
        try Data(#"{"signal_log":"/tmp/product-signal.jsonl"}"#.utf8)
            .write(to: configurationDirectory.appendingPathComponent("config.json"))
        try Data(#"{"signal_log":"/tmp/estate-signal.jsonl"}"#.utf8)
            .write(to: estateDirectory.appendingPathComponent("config.json"))
        let record = EstateRecord(name: "transient", directory: estateDirectory, kind: .transient)

        EstateCatalog.$scopedConfigurationDirectory.withValue(configurationDirectory) {
            let target = SignalLogBuilder.target(settingsDirectory: EncoderSettings.settingsDirectory(of: record))
            #expect(target?.path == "/tmp/estate-signal.jsonl")
        }
    }
}
#endif
