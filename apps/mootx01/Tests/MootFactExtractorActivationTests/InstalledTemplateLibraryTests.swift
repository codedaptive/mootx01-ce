import CryptoKit
import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import Testing
@testable import MootFactExtractorActivation
@testable import Mootx01TestSupport

/// `mootx01 upgrade` reads the selector package the settings' `config.json`
/// names: none configured is nil, a relative path is refused, a v1 GLiClass
/// package is refused by name, and a configured Arctic or finder package
/// yields the library its selector uses.
@Suite struct InstalledTemplateLibraryTests {
    @Test func readsTheConfiguredSelectorPackage() throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("installed-library-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: root) }
        let settings = root.appendingPathComponent("settings"), package = root.appendingPathComponent("package")
        try FileManager.default.createDirectory(at: settings, withIntermediateDirectories: true)
        try FileManager.default.createDirectory(at: package.appendingPathComponent("templates"), withIntermediateDirectories: true)
        func write(_ object: [String: Any]) throws {
            try JSONSerialization.data(withJSONObject: object).write(to: settings.appendingPathComponent("config.json"))
        }
        #expect(try InstalledTemplateLibrary.load(settingsDirectory: settings) == nil)
        try write(["fact_extraction": [String: Any]()])
        #expect(try InstalledTemplateLibrary.load(settingsDirectory: settings) == nil)
        try write(["fact_extraction": ["selector_package": "relative/package"]])
        #expect(throws: FactExtractionError.self) { try InstalledTemplateLibrary.load(settingsDirectory: settings) }
        // Read as activation reads it, with the texts both ports share: a repeated key, and a selector that names no
        // existing directory, are refused. Rust: `installed_template_library_reads_the_estates_selector_package`.
        try Data(#"{"fact_extraction":{"selector_package":"/a","selector_package":"/b"}}"#.utf8)
            .write(to: settings.appendingPathComponent("config.json"))
        #expect(throws: FactExtractionError.invalidRequest("fact extraction configuration repeats a key")) {
            try InstalledTemplateLibrary.load(settingsDirectory: settings)
        }
        try write(["fact_extraction": ["selector_package": settings.appendingPathComponent("absent").path]])
        #expect(throws: FactExtractionError.invalidRequest("fact_extraction.selector_package must be an absolute directory")) {
            try InstalledTemplateLibrary.load(settingsDirectory: settings)
        }
        let template = #"{"schema_version":2,"template":"age","parent":"Demographics","shape":"factoid","bit":0,"fields":["subject","value","qualifier"],"field_types":{"subject":"string","value":"string","qualifier":"string"},"required_fields":["subject","value"],"variants":{},"slot_map":{"subject":["subject"],"value":["age"]},"fixed":{},"extras":[],"projection":{"subject":["subject"],"predicates":[{"predicate":"other_fact","object":"value"}]}}"#
        try Data(template.utf8).write(to: package.appendingPathComponent("templates/age.json"))
        func sha(_ text: String) -> String { SHA256.hash(data: Data(text.utf8)).map { String(format: "%02x", $0) }.joined() }
        let fileSHA = sha(template), identity = sha("age.json\t\(fileSHA)\n")
        let manifest: [String: Any] = ["schema_version": 1, "architecture": "arctic-cls-multihead-v1",
            "head_order": ["categories"], "heads": ["categories": ["kind": "multilabel", "labels": ["age"]]],
            "template_files_sha256": ["age.json": fileSHA], "template_sha256": identity,
            "template_identity_format": "filename-tab-sha256-newline-v1"]
        try JSONSerialization.data(withJSONObject: manifest).write(to: package.appendingPathComponent("selector_manifest.json"))
        try write(["fact_extraction": ["selector_package": package.path]])
        let library = try #require(try InstalledTemplateLibrary.load(settingsDirectory: settings))
        #expect(library.digest == identity)
        #expect(library.templates.keys.sorted() == ["age"])
        // A package whose template identity does not match its bytes is refused, as serve refuses it.
        var mismatched = manifest
        mismatched["template_sha256"] = String(repeating: "0", count: 64)
        try JSONSerialization.data(withJSONObject: mismatched).write(to: package.appendingPathComponent("selector_manifest.json"))
        #expect(throws: FactExtractionError.self) { try InstalledTemplateLibrary.load(settingsDirectory: settings) }
        // A package built with a schema_version 1 library is refused by name: it must be re-exported.
        let v1 = #"{"schema_version":1,"template":"age","parent":"Demographics","bit":0,"fields":["subject","age"],"field_types":{"subject":"string","age":"string"},"required_fields":["subject","age"],"variants":{},"projection":{"subject":["subject"],"predicates":[{"predicate":"other_fact","object":"age"}]}}"#
        try Data(v1.utf8).write(to: package.appendingPathComponent("templates/age.json"))
        let v1SHA = sha(v1)
        var old = manifest
        old["template_files_sha256"] = ["age.json": v1SHA]
        old["template_sha256"] = sha("age.json\t\(v1SHA)\n")
        try JSONSerialization.data(withJSONObject: old).write(to: package.appendingPathComponent("selector_manifest.json"))
        #expect(throws: FactTemplateLibraryError.unsupportedSchemaVersion(template: "age", version: 1)) {
            try InstalledTemplateLibrary.load(settingsDirectory: settings)
        }
        // A single-selector GLiClass package of contract 1.x is refused by name.
        try JSONSerialization.data(withJSONObject: ["schema_version": 1, "architecture": "gliclass-template-selector-v1"])
            .write(to: package.appendingPathComponent("selector_manifest.json"))
        #expect(throws: FactExtractionError.invalidRequest(SelectorTemplatePackage.gliclassV1Refusal)) {
            try InstalledTemplateLibrary.load(settingsDirectory: settings)
        }
        // A finder package (kgf-finders-v2) yields its verified library.
        let finders = try FinderPackageFixture.make()
        defer { try? FileManager.default.removeItem(at: finders) }
        try write(["fact_extraction": ["selector_package": finders.path]])
        let findersLibrary = try #require(try InstalledTemplateLibrary.load(settingsDirectory: settings))
        #expect(findersLibrary.templates.keys.sorted() == ["age", "event"])
    }
}
