// testExtractor.swift: a fact extractor that returns no candidates, for the
// fact-extraction duty and on-edge activation suites.

import FactExtractionKit
import FactExtractionKitProviders

private let testSpec = FactExtractorModelSpec(
    providerID: "duty-reconciliation-provider",
    modelID: "duty-reconciliation-model",
    modelVersion: "0.1",
    schemaVersion: "1",
    extractorKind: .foundationModel,
    maximumInputCharacters: 2_000,
    maximumFactsPerSource: 4)

let testExtractor = ClosureFactExtractor(spec: testSpec) { _ in
    FactExtractionResponse(
        sourceDigest: "test",
        providerID: testSpec.providerID,
        modelID: testSpec.modelID,
        modelVersion: testSpec.modelVersion,
        schemaVersion: testSpec.schemaVersion,
        candidates: [])
}
