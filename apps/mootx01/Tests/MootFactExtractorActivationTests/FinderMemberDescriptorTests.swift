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

@Test("A finder's GLiClass member gets a gliclass-coreai descriptor whose runtime shape is the member manifest's")
func gliclassMemberDescriptorCarriesTheMemberShape() throws {
    let root = try FinderPackageFixture.make()
    defer { try? FileManager.default.removeItem(at: root) }
    let descriptor = try ProcessModelRuntime.gliclassMemberDescriptor(directory: root.appendingPathComponent("factoid_gliclass"))
    #expect(descriptor.architecture == "gliclass-coreai")
    // The member's graph is the fp16 Neural Engine export.
    #expect(descriptor.precision == "fp16")
    #expect(Set(descriptor.assets.map(\.name)) == ["model/weights.bin", "tokenizer.json", "member_manifest.json", "export-receipt.json"])
    // The charge is the member's measured-peak receipt, not an estimate.
    #expect(descriptor.estimatedPeakBytes == FinderPackageFixture.memberPeakBytes)
    #expect(try GliclassRuntimeShape.forPackage(descriptor, runtime: "gliclass-coreai")
        == GliclassRuntimeShape(labelCapacity: 1, sequenceLength: 1088, temperature: 1.44, classTokenPooling: .first))
}

@Test("A GLiClass member refuses schema 1, missing pooling and an unknown pooling mode")
func gliclassMemberDescriptorRefusesInvalidPoolingManifests() throws {
    let root = try FinderPackageFixture.make()
    defer { try? FileManager.default.removeItem(at: root) }
    let member = root.appendingPathComponent("factoid_gliclass")
    let manifestURL = member.appendingPathComponent("member_manifest.json")
    let original = try #require(try JSONSerialization.jsonObject(with: Data(contentsOf: manifestURL)) as? [String: Any])
    let cases: [(schemaVersion: Int, pooling: String?)] = [(1, "first"), (2, nil), (2, "max")]
    for invalid in cases {
        var manifest = original
        manifest["schema_version"] = invalid.schemaVersion
        if let pooling = invalid.pooling { manifest["class_token_pooling"] = pooling }
        else { manifest.removeValue(forKey: "class_token_pooling") }
        try JSONSerialization.data(withJSONObject: manifest).write(to: manifestURL)
        // Hash the rewritten manifest, so validation refuses its content rather than a stale asset.
        let descriptor = try ProcessModelRuntime.gliclassMemberDescriptor(directory: member)
        try descriptor.validateAssets()
        #expect(throws: FactExtractionError.invalidRequest("invalid GLiClass finder member")) {
            try GliclassMemberManifest(directory: member, runtime: "gliclass-coreai")
        }
        #expect(throws: RuntimeFailure.unsupportedPackage) {
            try GliclassRuntimeShape.forPackage(descriptor, runtime: "gliclass-coreai")
        }
    }
}

@Test("A finder's Arctic member gets an arctic-finder-member-coreai descriptor over every file it holds",
      arguments: [
          (files: ["vocab.txt"], tokenizerHash: ""),
          (files: ["tokenizer.json"], tokenizerHash: "b10765f221b6dbcd97635cf7d185beacc844ed605d091dc542d70c25e32ccb6a"),
          (files: ["vocab.txt", "tokenizer.json"], tokenizerHash: nil),
          (files: [], tokenizerHash: nil),
      ] as [(files: [String], tokenizerHash: String?)])
func arcticMemberDescriptorListsTheMemberFiles(files: [String], tokenizerHash: String?) throws {
    let root = try FinderPackageFixture.make()
    defer { try? FileManager.default.removeItem(at: root) }
    let member = root.appendingPathComponent("fact_arctic")
    if !files.contains("vocab.txt") { try FileManager.default.removeItem(at: member.appendingPathComponent("vocab.txt")) }
    if files.contains("tokenizer.json") {
        try Data(#"{"model":{"type":"Unigram"}}"#.utf8).write(to: member.appendingPathComponent("tokenizer.json"))
    }
    guard let tokenizerHash, let tokenizerFile = files.first else {
        #expect(throws: FactExtractionError.invalidRequest("invalid Arctic finder member")) {
            try ProcessModelRuntime.arcticMemberDescriptor(directory: member)
        }
        return
    }
    let descriptor = try ProcessModelRuntime.arcticMemberDescriptor(directory: member)
    #expect(descriptor.architecture == "arctic-finder-member-coreai")
    #expect(descriptor.backendABI == "arctic-finder-member-v1")
    #expect(descriptor.precision == "fp16")
    #expect(Set(descriptor.assets.map(\.name)) == ["model/weights.bin", tokenizerFile, "member_manifest.json", "export-receipt.json"])
    #expect(descriptor.estimatedPeakBytes == FinderPackageFixture.memberPeakBytes)
    #expect(descriptor.tokenizerHash == tokenizerHash)
    try descriptor.validateAssets()
    try Data("changed".utf8).write(to: member.appendingPathComponent("selector.aimodel/weights.bin"))
    #expect(throws: (any Error).self) { try descriptor.validateAssets() }
}

@Test("A finder member charges the larger of installed bytes and a usable peak", arguments: MeasuredReceipt.allCases)
func finderMemberChargesItsReceipt(_ row: MeasuredReceipt) throws {
    let root = try FinderPackageFixture.make()
    defer { try? FileManager.default.removeItem(at: root) }
    let member = root.appendingPathComponent("factoid_gliclass")
    try row.check(at: member.appendingPathComponent("export-receipt.json"),
                  bare: 3_584_261, malformed: 3_584_269, wrongSchema: 3_584_313,
                  floored: 3_584_305, measured: 3_584_335) {
        try ProcessModelRuntime.gliclassMemberDescriptor(directory: member)
    }
}
#endif
