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

/// The quality-level status lines match the Rust port line for line.
@Test("Status reports the finder package's quality levels: no map, the fallback at the estate's levels, curves, a refused map or level row")
func factChainStatusReportsTheQualityLevels() throws {
    let directory = FileManager.default.temporaryDirectory.appendingPathComponent("fact-levels-status-\(UUID().uuidString)")
    defer { try? FileManager.default.removeItem(at: directory) }
    try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
    let plainPackage = try FinderPackageFixture.make()
    defer { try? FileManager.default.removeItem(at: plainPackage) }
    let leveled = try FinderPackageFixture.make(levelMap: true)
    defer { try? FileManager.default.removeItem(at: leveled) }
    func lines(_ selector: URL, _ levels: [String: String] = [:], mode: String? = nil) throws -> [String] {
        try JSONSerialization.data(withJSONObject: ["fact_extraction": ["selector_package": selector.path]])
            .write(to: directory.appendingPathComponent("config.json"))
        let preferences = FactChainPreferences(rows: mode.map { [.factThresholdMode: $0] } ?? [:], levels: levels)
        return FactChainSwitches.statusLines(settingsDirectory: directory, preferences: preferences)
    }
    #expect(try lines(plainPackage, ["age": "80"])[2] == "Fact quality levels: no level map (every kind keeps its bins cut)")
    #expect(try lines(leveled)[2] == "Fact quality levels: fallback event 90 -> bins cut")
    #expect(try lines(leveled, ["age": "85"])[2] == "Fact quality levels: fallback age 85 -> 80, event 90 -> bins cut")
    #expect(try lines(leveled, ["age": "80"], mode: "curves")[2] == "Fact quality levels: not applied (curves mode)")
    #expect(try lines(leveled, ["age": "70"]) == ["Fact threshold mode: unavailable (fact_extraction.level.age must be 95, 90, 85, 80 or 75)",
        "Fact judge: unavailable (fact_extraction.level.age must be 95, 90, 85, 80 or 75)",
        "Fact quality levels: unavailable (fact_extraction.level.age must be 95, 90, 85, 80 or 75)"])
    // A null pin is no pin, as the package load reads it: status agrees with activation.
    let manifestURL = plainPackage.appendingPathComponent("selector_manifest.json")
    var manifest = try #require(try JSONSerialization.jsonObject(with: Data(contentsOf: manifestURL)) as? [String: Any])
    manifest["level_map_sha256"] = NSNull()
    try JSONSerialization.data(withJSONObject: manifest).write(to: manifestURL)
    _ = try FactFinderPackage(directory: plainPackage, runtime: "gliclass-coreai")
    #expect(try lines(plainPackage)[2] == "Fact quality levels: no level map (every kind keeps its bins cut)")
    // A level map the manifest does not pin is refused as the package load refuses it.
    try FinderPackageFixture.levelMap.write(to: plainPackage.appendingPathComponent("level-map.json"))
    #expect(try lines(plainPackage)[2] == "Fact quality levels: unavailable (invalid finder level map)")
}
