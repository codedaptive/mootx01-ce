#if os(macOS) && canImport(CoreAI)
import CryptoKit
import FactExtractionKit
import FactExtractionKitProviders
import Foundation
@testable import GeniusLocusKit
import ModelRuntimeKit
import Testing
@testable import MootFactExtractorActivation
@testable import Mootx01TestSupport

@Test("A standalone Arctic package's descriptor passes the manager's asset check")
func arcticSelectorDescriptorPassesTheAssetCheck() throws {
    let root = try ArcticPackageFixture.make()
    defer { try? FileManager.default.removeItem(at: root) }
    let descriptor = try ProcessModelRuntime.arcticSelectorDescriptor(directory: root)
    #expect(descriptor.architecture == "arctic-template-selector-coreai")
    // The manager runs this check before it opens a session.
    try descriptor.validateAssets()
}

@Test("A standalone Arctic package activates selected Tiny under a recipe that names the span rule, so completions made under another split re-extract")
func arcticSelectedRecipeCarriesTheSpanRule() throws {
    let root = try ArcticPackageFixture.make()
    defer { try? FileManager.default.removeItem(at: root) }
    let (tiny, _) = try tinyAssets(in: root)
    let tokenizer = root.appendingPathComponent("tokenizer.json")
    if !FileManager.default.fileExists(atPath: tokenizer.path) { try Data("{}".utf8).write(to: tokenizer) }
    let manifest = try ArcticSelectorManifest(directory: root)
    let extractor = try #require(try ProcessModelRuntime.extractor(assetURL: tiny, tokenizerURL: tokenizer,
        modelVersion: "test", selectorDirectory: root) as? SelectedTinyFactExtractor)
    #expect(extractor.spec.schemaVersion == "arctic-selected-tiny-v2/arctic-span-split-v2/" + manifest.templateSHA256)
    // The arctic-span-split-v1 recipe has no span rule; its completions do not match this one.
    let spec = extractor.spec
    let v1 = FactExtractorModelSpec(providerID: spec.providerID, modelID: spec.modelID, modelVersion: spec.modelVersion,
        schemaVersion: "arctic-selected-tiny-v2/" + manifest.templateSHA256, extractorKind: spec.extractorKind,
        maximumInputCharacters: spec.maximumInputCharacters, maximumFactsPerSource: spec.maximumFactsPerSource)
    #expect(GeniusLocusKit.factWorkflowRecipe("facts", spec: v1)
        != GeniusLocusKit.factWorkflowRecipe("facts", spec: extractor.spec))
}

@Test("An unknown selector architecture, or a v1 GLiClass package by name, refuses the package, so extraction stays off")
func unknownAndV1SelectorArchitecturesAreRefused() throws {
    let root = try FinderPackageFixture.make()
    defer { try? FileManager.default.removeItem(at: root) }
    let (tiny, _) = try tinyAssets(in: root)
    for (architecture, reason) in [("unknown-selector-v1", "unsupported selector architecture"),
                                   ("gliclass-template-selector-v1", SelectorTemplatePackage.gliclassV1Refusal)] {
        try JSONSerialization.data(withJSONObject: ["schema_version": 1, "architecture": architecture])
            .write(to: root.appendingPathComponent("selector_manifest.json"))
        #expect(throws: FactExtractionError.invalidRequest(reason)) {
            try ProcessModelRuntime.extractor(assetURL: tiny, tokenizerURL: root.appendingPathComponent("tokenizer.json"),
                modelVersion: "test", selectorDirectory: root)
        }
    }
}

/// Cross-port contract: a selector manifest that the two ports' parsers do not read alike is refused before it is decoded, so neither port runs its finders.
@Test("A selector manifest both parsers do not read alike is refused before it is decoded, so neither port runs its finders")
func aSelectorManifestNotWellFormedIsRefused() throws {
    let limit = FactJSONKeys.maximumNesting
    let root = try FinderPackageFixture.make()
    defer { try? FileManager.default.removeItem(at: root) }
    let path = root.appendingPathComponent("selector_manifest.json")
    let text = try String(contentsOf: path, encoding: .utf8)
    var trimmed = text.trimmingCharacters(in: .whitespacesAndNewlines)
    trimmed.removeLast()
    for damaged in ["\u{FEFF}" + text, trimmed + ",}",
                    trimmed + #","x":"# + String(repeating: "[", count: limit) + String(repeating: "]", count: limit) + "}"] {
        try Data(damaged.utf8).write(to: path)
        #expect(throws: FactExtractionError.invalidRequest("invalid finder package manifest")) {
            try FactFinderPackage(directory: root, runtime: "gliclass-coreai")
        }
        // The architecture read every selector path starts from stops it first, with the shared text.
        #expect(throws: FactExtractionError.invalidRequest("selector manifest is not JSON")) {
            try SelectorTemplatePackage.architecture(directory: root)
        }
    }
    // Text the struct decoder would skip unchecked (an unknown field's bad number) is not well formed either.
    for unknown in [#","n":01}"#, #","n":-1e400}"#] {
        try Data((trimmed + unknown).utf8).write(to: path)
        #expect(throws: FactExtractionError.invalidRequest("invalid finder package manifest")) {
            try FactFinderPackage(directory: root, runtime: "gliclass-coreai")
        }
    }
    // A repeated architecture would send the ports to different selectors: refused at the read every path starts from.
    try Data(#"{"architecture":"arctic-cls-multihead-v1","architecture":"kgf-finders-v2"}"#.utf8).write(to: path)
    #expect(throws: FactExtractionError.invalidRequest("selector manifest repeats a key")) {
        try SelectorTemplatePackage.architecture(directory: root)
    }
}
#endif
