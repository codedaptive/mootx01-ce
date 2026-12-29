import CryptoKit
import FactExtractionKit
import FactExtractionKitProviders
import Foundation
@testable import GeniusLocusKit
import MootProductIdentity
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import MootFactExtractorActivation
@testable import Mootx01TestSupport

@Test("Explicit Arctic selector configuration rejects non-absolute and non-string paths")
func arcticSelectorConfigurationIsExplicit() throws {
    let directory = FileManager.default.temporaryDirectory.appendingPathComponent("arctic-config-\(UUID().uuidString)")
    defer { try? FileManager.default.removeItem(at: directory) }
    try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
    #expect(try ArcticSelectorConfiguration.directory(settingsDirectory: directory) == nil)
    let config = directory.appendingPathComponent("config.json")
    for invalid in ["\"relative/package\"", "false", "null", "\"\""] {
        try Data("{\"fact_extraction\":{\"selector_package\":\(invalid)}}".utf8).write(to: config)
        #expect(throws: (any Error).self) {
            try ArcticSelectorConfiguration.directory(settingsDirectory: directory)
        }
    }
    for invalidRoot in ["[]", "{\"fact_extraction\":false}"] {
        try Data(invalidRoot.utf8).write(to: config)
        #expect(throws: (any Error).self) {
            try ArcticSelectorConfiguration.directory(settingsDirectory: directory)
        }
    }
    // An absolute path that names no directory is refused.
    let missing = directory.appendingPathComponent("absent").path
    try JSONSerialization.data(withJSONObject: ["fact_extraction": ["selector_package": missing]]).write(to: config)
    #expect(throws: FactExtractionError.invalidRequest("fact_extraction.selector_package must be an absolute directory")) {
        try ArcticSelectorConfiguration.directory(settingsDirectory: directory)
    }
    let installed = directory.appendingPathComponent("selector")
    try FileManager.default.createDirectory(at: installed, withIntermediateDirectories: true)
    try JSONSerialization.data(withJSONObject: ["fact_extraction": ["selector_package": installed.path]]).write(to: config)
    #expect(try ArcticSelectorConfiguration.directory(settingsDirectory: directory)?.path == installed.path)
}

@Test("The threshold-mode row is bins or curves; absent leaves the package's; anything else refuses")
func thresholdModeSettingIsExplicit() throws {
    func mode(_ rows: [EstatePreferenceRow: String]) throws -> FactRouterThresholdMode? {
        try ArcticSelectorConfiguration.thresholdMode(FactChainPreferences(rows: rows))
    }
    #expect(try mode([:]) == nil)
    #expect(try mode([.factJudge: "on"]) == nil)
    for (name, expected) in [("bins", FactRouterThresholdMode.bins), ("curves", .curves)] {
        #expect(try mode([.factThresholdMode: name]) == expected)
    }
    for invalid in ["learned", "Bins", "1", ""] {
        #expect(throws: FactExtractionError.invalidRequest("fact_extraction.threshold_mode must be bins or curves")) {
            try mode([.factThresholdMode: invalid])
        }
    }
}

#if os(macOS) && canImport(CoreAI)
@Test("The extractor unit row reads unset as gpu and refuses any other value")
func extractorUnitReadsAndRefuses() throws {
    #expect(try FactChainPreferences.unset.extractorUnit() == .gpu)
    #expect(try FactChainPreferences(rows: [.factExtractorUnit: "gpu"]).extractorUnit() == .gpu)
    #expect(try FactChainPreferences(rows: [.factExtractorUnit: "neural_engine"]).extractorUnit() == .neuralEngine)
    for invalid in ["neural-engine", "cpu", "GPU"] {
        #expect(throws: FactExtractionError.invalidRequest("fact_extraction.extractor_unit must be gpu or neural_engine")) {
            try FactChainPreferences(rows: [.factExtractorUnit: invalid]).extractorUnit()
        }
    }
}
#endif

@Test("A config.json that repeats a key is refused before any switch is read, since the ports would read different values")
func aConfigThatRepeatsAKeyIsRefused() throws {
    let directory = FileManager.default.temporaryDirectory.appendingPathComponent("repeat-config-\(UUID().uuidString)")
    defer { try? FileManager.default.removeItem(at: directory) }
    try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
    let config = directory.appendingPathComponent("config.json")
    let refusal = FactExtractionError.invalidRequest("fact extraction configuration repeats a key")
    // Duplicate keys: which value wins depends on the reader, so the file is refused.
    try Data(#"{"fact_extraction":{"judge":"off","judge":"on","threshold_mode":"curves","threshold_mode":"bins"}}"#.utf8).write(to: config)
    #expect(throws: refusal) { try ArcticSelectorConfiguration.directory(settingsDirectory: directory) }
    #expect(FactChainSwitches.statusLines(settingsDirectory: directory, preferences: .unset)
        == ["Fact threshold mode: unavailable (fact extraction configuration repeats a key)",
            "Fact judge: unavailable (fact extraction configuration repeats a key)",
            "Fact quality levels: unavailable (fact extraction configuration repeats a key)"])
    // A repeat anywhere in the file, and text that does not parse, which is refused as such.
    try Data(#"{"fact_extraction":{},"fact_extraction":{"judge":"on"}}"#.utf8).write(to: config)
    #expect(throws: refusal) { try ArcticSelectorConfiguration.directory(settingsDirectory: directory) }
    try Data(#"{"fact_extraction":"#.utf8).write(to: config)
    #expect(throws: FactExtractionError.invalidRequest("fact extraction configuration must be an object")) {
        try ArcticSelectorConfiguration.directory(settingsDirectory: directory)
    }
    // Refused: UTF-16, a byte-order mark, a trailing comma, and nesting
    // past the shared limit, are refused.
    let limit = FactJSONKeys.maximumNesting
    let nested = String(repeating: "[", count: limit + 1) + String(repeating: "]", count: limit + 1)
    let deepOK = #"{"x":"# + String(repeating: "[", count: limit - 1) + String(repeating: "]", count: limit - 1) + "}"
    for bad in [try #require(#"{"fact_extraction":{"judge":"on"}}"#.data(using: .utf16LittleEndian)),
                Data([0xEF, 0xBB, 0xBF]) + Data("{}".utf8), Data(#"{"fact_extraction":{"judge":"on",}}"#.utf8),
                Data(#"{"a":[1,]}"#.utf8), Data(nested.utf8)] {
        try bad.write(to: config)
        #expect(throws: FactExtractionError.invalidRequest("fact extraction configuration must be an object")) {
            try ArcticSelectorConfiguration.directory(settingsDirectory: directory)
        }
    }
    // A comma or bracket inside a string is text, and nesting at the limit reads.
    try Data(#"{"fact_extraction":{"note":",}]"}}"#.utf8).write(to: config)
    #expect(try ArcticSelectorConfiguration.directory(settingsDirectory: directory) == nil)
    try Data(deepOK.utf8).write(to: config)
    #expect(try ArcticSelectorConfiguration.directory(settingsDirectory: directory) == nil)
    // A config.json that cannot be read (here a directory) is unreadable.
    try FileManager.default.removeItem(at: config)
    try FileManager.default.createDirectory(at: config, withIntermediateDirectories: true)
    #expect(FactChainSwitches.statusLines(settingsDirectory: directory, preferences: .unset)
        == ["Fact threshold mode: unavailable (fact extraction configuration is unreadable)",
            "Fact judge: unavailable (fact extraction configuration is unreadable)",
            "Fact quality levels: unavailable (fact extraction configuration is unreadable)"])
}
