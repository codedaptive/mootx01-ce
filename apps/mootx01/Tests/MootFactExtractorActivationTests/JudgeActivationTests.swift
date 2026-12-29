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

/// Cross-port refusal order: a judge manifest that is not well formed is refused first in both ports, whatever else is wrong.
@Test("A judge manifest that is not well formed names that refusal first, whatever else is wrong")
func aJudgeManifestNotWellFormedIsRefusedFirst() throws {
    let selector = try FinderPackageFixture.make()
    defer { try? FileManager.default.removeItem(at: selector) }
    let package = try FactFinderPackage(directory: selector, runtime: "gliclass-coreai")
    let judge = try judgePackage(templateSHA256: package.templateSHA256, schemaVersion: 3)
    defer { try? FileManager.default.removeItem(at: judge) }
    let manifest = judge.appendingPathComponent("judge_manifest.json")
    #expect(throws: FactExtractionError.invalidRequest("unsupported judge manifest schema_version")) {
        try FactJudgePackage(directory: judge, templateSHA256: package.templateSHA256)
    }
    try (Data([0xEF, 0xBB, 0xBF]) + Data(contentsOf: manifest)).write(to: manifest)
    #expect(throws: FactExtractionError.invalidRequest("judge manifest is invalid")) {
        try FactJudgePackage(directory: judge, templateSHA256: package.templateSHA256)
    }
}

@Test("A finder package activates the two finders; a stub judge's identity joins the extractor's, and no judge leaves the identity unchanged")
func findersAndJudgeActivateThroughTheRuntime() throws {
    let selector = try FinderPackageFixture.make()
    defer { try? FileManager.default.removeItem(at: selector) }
    let (tiny, _) = try tinyAssets(in: selector)
    let tokenizer = selector.appendingPathComponent("tokenizer.json")
    let package = try FactFinderPackage(directory: selector, runtime: "gliclass-coreai")
    let judge = try judgePackage(templateSHA256: package.templateSHA256)
    defer { try? FileManager.default.removeItem(at: judge) }
    let plain = try #require(try ProcessModelRuntime.extractor(assetURL: tiny, tokenizerURL: tokenizer,
        modelVersion: "test", selectorDirectory: selector) as? SelectedTinyFactExtractor)
    let judged = try #require(try ProcessModelRuntime.extractor(assetURL: tiny, tokenizerURL: tokenizer,
        modelVersion: "test", selectorDirectory: selector,
        judgeDirectory: judge) as? SelectedTinyFactExtractor)
    #expect(plain.judge == nil)
    #expect(plain.spec.schemaVersion == "kgf-finders-selected-tiny-v2/arctic-span-split-v2/" + package.templateSHA256)
    #expect(plain.library.digest == package.templateSHA256)
    // Judge off: `<Tiny package id>:<manifest sha>:<vocab sha>:<member package ids>` in pass order
    // (finders fact, factoid; variants; seeds), so a judge-off estate never re-extracts.
    let members = [try ProcessModelRuntime.arcticMemberDescriptor(directory: selector.appendingPathComponent("fact_arctic")).packageID,
                   try ProcessModelRuntime.gliclassMemberDescriptor(directory: selector.appendingPathComponent("factoid_gliclass")).packageID]
    let parts = try #require(plain.executionIdentity).split(separator: ":", omittingEmptySubsequences: false).map(String.init)
    #expect(parts.count == 5)
    #expect(Array(parts.dropFirst()) == [package.manifestSHA256, package.vocabSHA256] + members)
    #expect(parts.first?.count == 64 && parts.first?.allSatisfy(\.isHexDigit) == true)
    // The judge scores through the runtime manager, charged as a backend: a stub, with no model, at its
    // installed bytes.
    let runtimeJudge = try #require(judged.judge as? RuntimeFactJudge)
    #expect(runtimeJudge.descriptor.backendABI == FactJudgeRuntime.backendABI)
    #expect(runtimeJudge.descriptor.estimatedPeakBytes == runtimeJudge.descriptor.installedBytes)
    let manifestSHA = FinderPackageFixture.sha(try Data(contentsOf: judge.appendingPathComponent("judge_manifest.json")))
    #expect(judged.executionIdentity == plain.executionIdentity! + ":judge:" + manifestSHA)
    #expect(judged.spec == plain.spec)
}

@Test("An invalid judge package, or a judge without a selector, refuses activation so extraction stays off")
func invalidJudgePackageRefusesActivation() throws {
    let selector = try FinderPackageFixture.make()
    defer { try? FileManager.default.removeItem(at: selector) }
    let (tiny, _) = try tinyAssets(in: selector)
    let tokenizer = selector.appendingPathComponent("tokenizer.json")
    let mismatched = try judgePackage(templateSHA256: "another-library")
    defer { try? FileManager.default.removeItem(at: mismatched) }
    // A schema 1 manifest is the keep/discard form; contract 2.0.0 C17 refuses it.
    let gateForm = try judgePackage(templateSHA256: SelectorTemplatePackage.installedLibrary(directory: selector).digest, schemaVersion: 1)
    defer { try? FileManager.default.removeItem(at: gateForm) }
    for judge in [mismatched, gateForm] {
        #expect(throws: FactExtractionError.self) {
            try ProcessModelRuntime.extractor(assetURL: tiny, tokenizerURL: tokenizer,
                modelVersion: "test", selectorDirectory: selector, judgeDirectory: judge)
        }
    }
    #expect(throws: FactExtractionError.invalidRequest("a judge package needs a selector package")) {
        try ProcessModelRuntime.extractor(assetURL: tiny, tokenizerURL: tokenizer,
            modelVersion: "test", judgeDirectory: mismatched)
    }
}
#endif
