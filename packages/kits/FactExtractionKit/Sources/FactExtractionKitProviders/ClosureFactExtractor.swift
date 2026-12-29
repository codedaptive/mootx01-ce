import FactExtractionKit
import Foundation

/// Testable provider adapter used by hosts whose inference runtime is supplied
/// out of process. The production resident-worker client conforms through the
/// same closure-shaped seam without leaking process types into the contract.
public struct ClosureFactExtractor: FactExtractor {
    public let spec: FactExtractorModelSpec
    public let executionIdentity: String?
    private let inference: @Sendable (FactExtractionRequest) async throws -> FactExtractionResponse

    public init(
        spec: FactExtractorModelSpec,
        executionIdentity: String? = nil,
        inference: @escaping @Sendable (FactExtractionRequest) async throws -> FactExtractionResponse
    ) {
        self.spec = spec
        self.executionIdentity = executionIdentity
        self.inference = inference
    }

    public func extract(_ request: FactExtractionRequest) async throws -> FactExtractionResponse {
        guard request.maximumFacts > 0,
              request.maximumFacts <= spec.maximumFactsPerSource,
              request.sourceText.unicodeScalars.count <= spec.maximumInputCharacters else {
            throw FactExtractionError.invalidRequest("request exceeds the active extractor recipe")
        }
        return try await inference(request)
    }
}
