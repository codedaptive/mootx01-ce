import Foundation
import GeniusLocusKit
import LatticeLib
import ModelRuntimeKit
import Testing

private actor LabelRecordingBackend: ModelRuntimeBackend {
    private(set) var labels: [RuntimeLabel] = []

    func classify(_ request: ClassificationRequest) async throws -> RuntimeClassification {
        labels.append(contentsOf: request.labels)
        return RuntimeClassification(requestID: request.requestID,
            scores: request.labels.map { RuntimeScore(labelID: $0.id, value: 0.5) },
            coveredLabels: request.labels.count, truncated: false)
    }
    func generate(_ request: StructuredGenerationRequest) async throws -> RuntimeGeneration {
        throw RuntimeFailure.inferenceFailed
    }
    func cancel(requestID: UUID) async {}
    func observedMemory(now: Date) async -> RuntimeMemorySample {
        RuntimeMemorySample(residentBytes: nil, workerBytes: nil, sampledAt: now)
    }
    func unload() async {}
}

private struct LabelRecordingFactory: ModelRuntimeBackendFactory {
    let backend: LabelRecordingBackend
    func load(descriptor: ModelPackageDescriptor) async throws -> any ModelRuntimeBackend { backend }
}

@Suite struct RuntimeLatticeScorerLabelTextTests {
    @Test func sendsCatalogDescriptiveTextForEveryLabel() async throws {
        func descriptor(_ id: String) -> ModelPackageDescriptor {
            ModelPackageDescriptor(packageID: id, checkpointRevision: "test", assets: [], tokenizerHash: "",
                architecture: "test", precision: "fp32", backendABI: "test", adapterVersion: "1",
                supportedTaskKinds: ["classification"], languages: ["en"], inputLimit: 4096,
                outputLimit: 0, installedBytes: 0, estimatedPeakBytes: 1)
        }
        let backend = LabelRecordingBackend()
        let manager = ModelRuntimeManager(limitBytes: 1000, hostPolicy: .inline,
            factory: LabelRecordingFactory(backend: backend), idleSeconds: 3600)
        let scorer = RuntimeLatticeScorer(manager: manager, descriptor: descriptor(try descriptor("").derivedPackageID()),
            providerRecipeID: "gliclass-candle-fdc-topics-v2", taskRecipeID: "filing",
            policyProfileID: "test", ownerID: "test", labelLimit: 14)
        let catalog = try #require(FDC.labelSet(depth: 1, language: "en"))
        let request = LatticeScoreRequest(sourceRevision: "revision", text: "science text", currentCode: "500",
            catalog: catalog, keep: 10, workBudget: 14)
        _ = try await scorer.score(request: request)
        let labels = await backend.labels
        let science = try #require(labels.first { $0.id == "fdc:500" })
        let catalogScience = try #require(catalog.labels.first { $0.labelID == "fdc:500" })
        #expect(catalogScience.descriptiveText == "Science + Natural history")
        #expect(science.text == "Science + Natural history")
        #expect(labels.count == catalog.labels.count)
        for label in catalog.labels {
            let sent = try #require(labels.first { $0.id == label.labelID })
            #expect(sent.text == label.descriptiveText)
        }
    }
}
