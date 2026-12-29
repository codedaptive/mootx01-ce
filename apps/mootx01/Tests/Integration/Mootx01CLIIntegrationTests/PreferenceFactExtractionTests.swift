#if os(macOS)
import Foundation
import Mootx01TestSupport
import Testing
@testable import mootx01

@Suite(.quietOutput) struct PreferenceFactExtractionTests {
    @Test func preferenceFactExtractionRoundTrip() throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        let home = root.appendingPathComponent("home", isDirectory: true)
        let estate = root.appendingPathComponent("estate", isDirectory: true)
        try FileManager.default.createDirectory(at: home, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }
        func run(_ arguments: [String], db: URL) throws -> (Int32, String, String) {
            try Self.run(["preference"] + arguments, db: db, root: root)
        }

        let untouched = root.appendingPathComponent("untouched")
        let bad = try run(["set", "fact-extraction", "maybe"], db: untouched)
        #expect(bad.0 != 0)
        #expect(bad.2.contains("invalid value 'maybe' for 'fact-extraction'; allowed: on, off"))
        #expect(!FileManager.default.fileExists(atPath: untouched.path))

        let fresh = try run(["get", "fact-extraction"], db: estate)
        try #require(fresh.0 == 0)
        #expect(fresh.1 == "off\n")
        let beforeList = try run(["list"], db: estate)
        try #require(beforeList.0 == 0)
        let legacy = try run(["get", "fact_extraction"], db: estate)
        try #require(legacy.0 == 0)
        let policy = try run(["set", "feature_preference.fact-extraction",
                              #"{"taskId":"fact-extraction","enabled":false,"desiredQualityProfile":"high"}"#], db: estate)
        try #require(policy.0 == 0, "\(policy.2)")
        let policyRow = try Self.row(try run(["get", "feature_preference.fact-extraction"], db: estate))
        #expect(policyRow["enabled"] as? Bool == false)
        #expect(policyRow["desiredQualityProfile"] as? String == "high")
        let setOn = try run(["set", "fact-extraction", "on"], db: estate)
        try #require(setOn.0 == 0)
        #expect(setOn.1 == "fact-extraction on\n")
        let readOn = try run(["get", "fact-extraction"], db: estate)
        try #require(readOn.0 == 0)
        #expect(readOn.1 == "on\n")
        let onRow = try Self.row(try run(["get", "feature_preference.fact-extraction"], db: estate))
        #expect(onRow["taskId"] as? String == "fact-extraction")
        #expect(onRow["enabled"] as? Bool == true)
        #expect(onRow["desiredQualityProfile"] as? String == "high")
        let list = try run(["list"], db: estate)
        try #require(list.0 == 0)
        #expect(list.1.components(separatedBy: "\n").first == "fact-extraction on")
        let rest = { (text: String) in text.components(separatedBy: "\n").dropFirst().filter { !$0.hasPrefix("feature_preference.") } }
        #expect(rest(list.1) == rest(beforeList.1))
        let legacyAfter = try run(["get", "fact_extraction"], db: estate)
        try #require(legacyAfter.0 == 0)
        #expect(legacyAfter.1 == legacy.1)
        let setOff = try run(["set", "fact-extraction", "off"], db: estate)
        try #require(setOff.0 == 0)
        #expect(setOff.1 == "fact-extraction off\n")
        let refused = try run(["set", "feature_preference.fact-extraction",
                               #"{"taskId":"fact-extraction","enabled":true}"#], db: estate)
        #expect(refused.0 != 0)
        #expect(refused.2 == "Error: invalid derivation: feature_preference.fact-extraction is set only through setFactExtractionEnabled\n")
        let readOff = try run(["get", "fact-extraction"], db: estate)
        try #require(readOff.0 == 0)
        #expect(readOff.1 == "off\n")
    }

    #if canImport(CoreAI)
    @Test func defaultsInstallLeavesFactExtractionUnset() throws {
        let fixture = try ModelsCommandTests.Setup(
            ModelsCommandTests.extractorFiles(receipt: ModelsCommandTests.receipt(ModelsCommandTests.weights)))
        defer { withExtendedLifetime(fixture) {} }
        let root = fixture.root
        try FileManager.default.createDirectory(at: root.appendingPathComponent("home"), withIntermediateDirectories: true)
        let estate = root.appendingPathComponent("estate")
        let before = try Self.run(["preference", "get", "fact-extraction"], db: estate, root: root)
        try #require(before.0 == 0)
        #expect(before.1 == "off\n")
        let pins = fixture.entry.files.map { ["path": $0.path, "sha256": $0.sha256, "bytes": $0.bytes] as [String: Any] }
        let manifest = root.appendingPathComponent("models.json")
        try ModelsCommandTests.Setup.manifest(tarball: fixture.entry.url, archive: fixture.entry.sha256,
                                              pins: pins, weights: ModelsCommandTests.weights).write(to: manifest)
        let install = try Self.run(["models", "install", "--defaults", "--manifest", manifest.path], db: estate, root: root)
        try #require(install.0 == 0)
        #expect(install.1.contains("✓ kgf-tiny-q4: installed at "))
        let raw = try Self.run(["preference", "get", "feature_preference.fact-extraction"], db: estate, root: root)
        try #require(raw.0 == 0)
        #expect(raw.1 == "default\n")
        let after = try Self.run(["preference", "get", "fact-extraction"], db: estate, root: root)
        try #require(after.0 == 0)
        #expect(after.1 == "off\n")
    }
    #endif

    private static func run(_ arguments: [String], db: URL, root: URL) throws -> (Int32, String, String) {
        var environment = ProcessInfo.processInfo.environment.filter { !$0.key.hasPrefix("MOOTX01_") }
        environment["HOME"] = root.appendingPathComponent("home").path
        environment["CFFIXED_USER_HOME"] = root.appendingPathComponent("home").path
        environment["XDG_DATA_HOME"] = root.appendingPathComponent("data").path
        let result = try runMootx01Binary(arguments + ["--db", db.path], environment: environment)
        return (result.status, result.stdout, result.stderr)
    }

    private static func row(_ result: (Int32, String, String)) throws -> [String: Any] {
        try #require(result.0 == 0)
        return try #require(try JSONSerialization.jsonObject(with: Data(result.1.utf8)) as? [String: Any])
    }
}
#endif
