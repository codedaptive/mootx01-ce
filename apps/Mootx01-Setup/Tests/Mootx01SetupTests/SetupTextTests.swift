// SetupTextTests.swift
//
// Unit tests for SetupText, the typed display text of the setup views.
// Covers: each case resolving its own Localizable.strings key, the English
// defaults when the resource bundle has no string table, and the "N clients
// detected" plural read from Localizable.stringsdict, with English grammar
// agreement when that file is absent.
//
// Fixture bundles are temporary directories that each test creates and removes.
// The shipped en.lproj is read only where a test checks its own table.

import Foundation
import Testing
@testable import Mootx01Setup

@Suite("SetupText display strings")
struct SetupTextTests {

    // MARK: - Fixtures

    /// The English text of every case: the en.lproj value and the `defaultValue`.
    /// The coverage check in `emptyBundleRendersEnglishDefaults` fails when a
    /// case is added without a row here.
    private static let englishDefaults: [SetupText: String] = [
        .headerTitle: "MOOTx01 Setup",
        .headerSubtitle: "Connect your AI clients to MOOTx01",
        .detectingProgress: "Scanning for AI clients…",
        .selectingIntegration: "Integration",
        .depthServer: "Server only",
        .depthSkills: "Skills",
        .depthPlugin: "Full plugin",
        .hintServer: "MCP server only — tools available to clients.",
        .hintSkills: "Server + the mootx01-memory skill.",
        .hintPlugin: "Server + native plugin (skill + commands) — fullest integration.",
        .noneDetected: "No AI clients detected",
        .skip: "Skip",
        .connect: "Connect",
        .installingProgress: "Connecting clients…",
        .completeTitle: "Setup Complete",
        .completeRestart: "Restart your AI clients to start using MOOTx01.",
        .done: "Done",
        .errorTitle: "Something went wrong",
        .close: "Close",
        .badgeInstalled: "Installed",
        .badgeNotFound: "Not found",
        .badgeConnected: "Already connected",
    ]

    /// Runs `body` with a fresh temporary directory and removes it afterwards,
    /// including when `body` throws. The shape matches ConvergenceDepthTests'
    /// withTempHome, which is private to that suite and so not reachable here.
    private func withTempBundle<T>(_ body: (URL) throws -> T) throws -> T {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent("setup-text-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }
        return try body(root)
    }

    /// Creates `<root>/en.lproj` and returns it. A resource bundle lays out its
    /// English table this way, so a fixture built the same way is a faithful one.
    private func makeEnglishLproj(in root: URL) throws -> URL {
        let lproj = root.appendingPathComponent("en.lproj", isDirectory: true)
        try FileManager.default.createDirectory(at: lproj, withIntermediateDirectories: true)
        return lproj
    }

    // MARK: - Key resolution

    @Test("each SetupText case resolves its own key")
    func eachCaseResolvesItsOwnKey() throws {
        try withTempBundle { root in
            let lproj = try makeEnglishLproj(in: root)
            // Every key maps to "X:<key>". A case that resolved a different key, or
            // fell back to its English default, would not produce its own "X:" string.
            let lines = SetupText.allCases.map { "\"\($0.key)\" = \"X:\($0.key)\";" }
            try lines.joined(separator: "\n").write(
                to: lproj.appendingPathComponent("Localizable.strings"),
                atomically: true, encoding: .utf8)
            let fixture = try #require(Bundle(url: root))
            // Guards the fixture: if the bundle cannot see en.lproj, the failures
            // below would be a fixture problem rather than a resolve problem.
            _ = try #require(fixture.url(forResource: "Localizable", withExtension: "strings",
                                         subdirectory: nil, localization: "en"))
            let en = Locale(identifier: "en")
            for text in SetupText.allCases {
                #expect(text.resolve(bundle: fixture, locale: en) == "X:" + text.key,
                        "\(text) did not resolve its own key \(text.key)")
            }
        }
    }

    @Test("a bundle without a string table renders every SetupText English default")
    func emptyBundleRendersEnglishDefaults() throws {
        try withTempBundle { root in
            let empty = try #require(Bundle(url: root))
            #expect(empty.url(forResource: "Localizable", withExtension: "strings") == nil)
            // The shipped English table: each value must equal the English default too.
            let lproj = try #require(Bundle.module.url(forResource: "en", withExtension: "lproj"))
            let english = try #require(Bundle(url: lproj))
            let en = Locale(identifier: "en")
            let sentinel = "\u{0}MISSING"
            #expect(Self.englishDefaults.count == SetupText.allCases.count,
                    "the English vector table must list every SetupText case")
            for text in SetupText.allCases {
                let expected = try #require(Self.englishDefaults[text])
                #expect(text.resolve(bundle: empty, locale: en) == expected)
                #expect(english.localizedString(forKey: text.key, value: sentinel, table: nil) == expected,
                        "en.lproj value of \(text.key) differs from the English default")
            }
        }
    }

    // MARK: - Plural: "N clients detected"

    @Test("the stringsdict renders 1 client detected and 2 clients detected")
    func stringsdictRendersEnglishPlurals() throws {
        let lproj = try #require(Bundle.module.url(forResource: "en", withExtension: "lproj"))
        let english = try #require(Bundle(url: lproj))
        // The shipped English stringsdict must exist. The test "detectedClients reads
        // the stringsdict" proves that it, and not the grammar default, drives the render.
        _ = try #require(english.url(forResource: "Localizable", withExtension: "stringsdict"))
        let en = Locale(identifier: "en")
        #expect(String(SetupText.detectedClients(1, bundle: english, locale: en).characters)
                == "1 client detected")
        #expect(String(SetupText.detectedClients(2, bundle: english, locale: en).characters)
                == "2 clients detected")
    }

    @Test("detectedClients reads the stringsdict")
    func detectedClientsReadsStringsdict() throws {
        try withTempBundle { root in
            let lproj = try makeEnglishLproj(in: root)
            // Distinct one and other forms, so a render of "ONE 1" or "MANY 2" can
            // only have come from this stringsdict and not the grammar default.
            let clients: [String: Any] = [
                "NSStringFormatSpecTypeKey": "NSStringPluralRuleType",
                "NSStringFormatValueTypeKey": "lld",
                "one": "ONE %lld",
                "other": "MANY %lld",
            ]
            let entry: [String: Any] = [
                "NSStringLocalizedFormatKey": "%#@clients@",
                "clients": clients,
            ]
            let stringsdict: [String: Any] = ["setup.selecting.detected": entry]
            let data = try PropertyListSerialization.data(
                fromPropertyList: stringsdict, format: .xml, options: 0)
            try data.write(to: lproj.appendingPathComponent("Localizable.stringsdict"))
            let fixture = try #require(Bundle(url: root))
            let en = Locale(identifier: "en")
            #expect(String(SetupText.detectedClients(1, bundle: fixture, locale: en).characters)
                    == "ONE 1")
            #expect(String(SetupText.detectedClients(2, bundle: fixture, locale: en).characters)
                    == "MANY 2")
        }
    }

    @Test("with no stringsdict the plural still renders English")
    func noStringsdictPluralRendersEnglish() throws {
        try withTempBundle { root in
            let empty = try #require(Bundle(url: root))
            #expect(empty.url(forResource: "Localizable", withExtension: "stringsdict") == nil)
            let en = Locale(identifier: "en")
            #expect(String(SetupText.detectedClients(1, bundle: empty, locale: en).characters)
                    == "1 client detected")
            #expect(String(SetupText.detectedClients(2, bundle: empty, locale: en).characters)
                    == "2 clients detected")
        }
    }
}
