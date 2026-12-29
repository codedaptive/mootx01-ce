import FactExtractionKit
import FactExtractionKitProviders
import GeniusLocusKit
import Testing
@testable import MootFactExtractorActivation

@Test("the Apple build obeys the master gate and logs an unavailable extractor", arguments: [
    AppleBuildRow(name: "master off", master: .off, available: true, makes: true, providerID: nil, logged: []),
    AppleBuildRow(name: "unavailable", master: .on, available: false, makes: true, providerID: nil,
                  logged: [unavailableLine]),
    AppleBuildRow(name: "make gives nothing", master: .on, available: true, makes: false, providerID: nil,
                  logged: [unavailableLine]),
    AppleBuildRow(name: "available and made", master: .on, available: true, makes: true,
                  providerID: "apple-test", logged: []),
])
func appleBuild(row: AppleBuildRow) {
    let spec = FactExtractorModelSpec(
        providerID: "apple-test", modelID: "apple", modelVersion: "1",
        schemaVersion: "kgfact-extraction-v1", extractorKind: .foundationModel,
        maximumInputCharacters: 10, maximumFactsPerSource: 1)
    let stub = ClosureFactExtractor(spec: spec) { request in
        FactExtractionResponse(
            sourceDigest: request.sourceDigest, providerID: spec.providerID,
            modelID: spec.modelID, modelVersion: spec.modelVersion,
            schemaVersion: spec.schemaVersion, candidates: [])
    }
    var logged: [String] = []
    let built = FactExtractorBuilder.apple(
        masterSetting: row.master, available: { row.available },
        make: { row.makes ? stub : nil }, log: { logged.append($0) })
    #expect(built?.spec.providerID == row.providerID)
    #expect(logged == row.logged)
}
