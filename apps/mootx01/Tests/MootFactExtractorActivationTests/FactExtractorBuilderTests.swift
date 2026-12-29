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

/// The live key source follows the table: a key appears once the switch is on
/// and a key set, and is gone as soon as the switch is off or the key cleared,
/// without a new extractor.
@Test("the live Jev key source follows the estate's rows at each read")
func liveJevKeyFollowsTheTable() async throws {
    let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    let table = EstatePreferenceTable(storage: storage)
    let source = FactChainPreferences.liveJevKey(table)
    let now = Date(timeIntervalSince1970: 0)
    #expect(await source() == nil, "off by default")
    _ = try await table.setJevJudge(judge: "on", key: "fixture-jev-key-NOT-REAL-7f3a9c", clearKey: false, allowPlaintextKey: true, now: now)
    #expect(await source()?.value == "fixture-jev-key-NOT-REAL-7f3a9c")
    _ = try await table.setJevJudge(judge: "off", key: nil, clearKey: false, allowPlaintextKey: true, now: now)
    #expect(await source() == nil, "the switch off stops it")
    _ = try await table.setJevJudge(judge: "on", key: nil, clearKey: true, allowPlaintextKey: false, now: now)
    #expect(await source() == nil, "a cleared key stops it")
    // A switch row that names nothing, written straight to the row store: no
    // setter writes a value outside on and off.
    _ = try await storage.rowStore.upsert(table: EstatePreferenceTable.tableName, values: [
        "key": .text("fact_judge_jev.switch"), "value": .text("maybe"), "updated_at": .text("1970-01-01T00:00:00Z")],
        conflictColumns: ["key"])
    #expect(await source() == nil, "a switch that names nothing keeps it off")
    // No description, dump or mirror of the preferences shows the key.
    let preferences = FactChainPreferences(rows: [.jevJudgeKey: "fixture-jev-key-NOT-REAL-7f3a9c"])
    var dumped = ""
    dump(preferences, to: &dumped)
    #expect(!"\(preferences) \(String(reflecting: preferences)) \(dumped)".contains("fixture-jev-key-NOT-REAL-7f3a9c"))
}

@Test("Swift builder obeys the master gate and selects Apple or NuExtract")
func builderSelectionAndMasterGate() throws {
    let root = FileManager.default.temporaryDirectory
        .appendingPathComponent("fact-extractor-builder-\(UUID().uuidString)", isDirectory: true)
    defer { try? FileManager.default.removeItem(at: root) }
    try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
    let asset = root.appendingPathComponent("model.aimodel", isDirectory: true)
    try FileManager.default.createDirectory(at: asset, withIntermediateDirectories: true)
    let tokenizer = root.appendingPathComponent("tokenizer.json")
    try Data("{}".utf8).write(to: tokenizer)
    let config = """
    {"fact_extraction":{"coreai_asset":"\(asset.path)","coreai_tokenizer":"\(tokenizer.path)","model_version":"test-v1"}}
    """
    try Data(config.utf8).write(to: root.appendingPathComponent("config.json"))
    let settings = MootProductIdentity.Settings.load(configurationDirectory: root)

    let appleSpec = FactExtractorModelSpec(
        providerID: "apple-test", modelID: "apple", modelVersion: "1",
        schemaVersion: "kgfact-extraction-v1", extractorKind: .foundationModel,
        maximumInputCharacters: 10, maximumFactsPerSource: 1)
    let nuSpec = FactExtractorModelSpec(
        providerID: "nu-test", modelID: "nu", modelVersion: "1",
        schemaVersion: "kgfact-extraction-v1", extractorKind: .specializedModel,
        maximumInputCharacters: 10, maximumFactsPerSource: 1)
    let apple = ClosureFactExtractor(spec: appleSpec) { request in
        FactExtractionResponse(
            sourceDigest: request.sourceDigest, providerID: appleSpec.providerID,
            modelID: appleSpec.modelID, modelVersion: appleSpec.modelVersion,
            schemaVersion: appleSpec.schemaVersion, candidates: [])
    }
    let nu = ClosureFactExtractor(spec: nuSpec) { request in
        FactExtractionResponse(
            sourceDigest: request.sourceDigest, providerID: nuSpec.providerID,
            modelID: nuSpec.modelID, modelVersion: nuSpec.modelVersion,
            schemaVersion: nuSpec.schemaVersion, candidates: [])
    }

    let off = FactExtractorBuilder.build(
        masterSetting: .off, extractorSetting: .apple, settings: settings,
        settingsDirectory: root, executableURL: root,
        appleAvailable: { true }, makeApple: { apple },
        makeNuExtract: { _, _, _ in nu }, log: { _ in })
    #expect(off == nil)

    let selectedApple = FactExtractorBuilder.build(
        masterSetting: .on, extractorSetting: .apple, settings: settings,
        settingsDirectory: root, executableURL: root,
        appleAvailable: { true }, makeApple: { apple },
        makeNuExtract: { _, _, _ in nu }, log: { _ in })
    #expect(selectedApple?.spec.providerID == "apple-test")

    let selectedNuExtract = FactExtractorBuilder.build(
        masterSetting: .on, extractorSetting: .nuextract, settings: settings,
        settingsDirectory: root, executableURL: root,
        appleAvailable: { true }, makeApple: { apple },
        makeNuExtract: { assetURL, tokenizerURL, version in
            #expect(assetURL == asset)
            #expect(tokenizerURL == tokenizer)
            #expect(version == "test-v1")
            return nu
        }, log: { _ in })
    #expect(selectedNuExtract?.spec.providerID == "nu-test")
}
