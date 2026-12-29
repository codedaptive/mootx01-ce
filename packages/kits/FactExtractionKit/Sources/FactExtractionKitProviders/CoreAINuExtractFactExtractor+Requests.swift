import FactExtractionKit
import Foundation
import ModelRuntimeKit

#if os(macOS)
extension CoreAINuExtractFactExtractor {
    public func extract(
        _ request: FactExtractionRequest
    ) async throws -> FactExtractionResponse {
        guard request.maximumFacts > 0,
              request.maximumFacts <= spec.maximumFactsPerSource,
              request.sourceText.unicodeScalars.count <= spec.maximumInputCharacters else {
            throw FactExtractionError.invalidRequest(
                "request exceeds the configured NuExtract recipe")
        }
        let payload = try Self.payload(request)
        let response = try await send(to: child, timeoutSeconds: requestTimeoutSeconds) { id in
            .init(protocolVersion: MootAIProtocol.version, requestID: id, extraction: payload)
        }
        guard let result = try? response.result?.decode(FactExtractionResponse.self) else {
            throw FactExtractionError.malformedResponse("mootai returned an invalid result/error envelope")
        }
        return result
    }

    public func generatePrompt(_ prompt: String, budget: FactWorkBudget) async throws -> String {
        guard !prompt.isEmpty, budget.maximumInputTokens > 0, budget.maximumChunks > 0,
              budget.maximumFacts > 0 else {
            throw FactExtractionError.invalidRequest("empty shaped prompt or work bound")
        }
        let payload = try Self.payload(ShapedPrompt(prompt: prompt, maximumInputTokens: budget.maximumInputTokens,
            maximumChunks: budget.maximumChunks, maximumFacts: budget.maximumFacts,
            deadlineUnixMilliseconds: budget.deadlineUnixMilliseconds))
        let response = try await send(to: child, timeoutSeconds: MootAIChild.exchangeTimeout(
            deadline: budget.deadlineUnixMilliseconds, fallback: requestTimeoutSeconds)) { id in
            .init(protocolVersion: MootAIProtocol.version, requestID: id, shapedPrompt: payload)
        }
        guard let output = response.rawOutput, response.result == nil else {
            throw FactExtractionError.malformedResponse("mootai returned an invalid result/error envelope")
        }
        return output
    }

    /// One request to the mootai child, hosting the extractor in it first
    /// (a change of hosting restarts the child between requests). A
    /// cancellation is `inferenceFailed("mootai request cancelled")`, which the
    /// runtime backend maps back to `RuntimeFailure.cancelled`; any other
    /// `RuntimeFailure` (the breaker's included) is `unavailable` by its wire
    /// name, so the work stays queued; a `MootAIFailure` is mapped by
    /// `FactExtractionError(mootAI:)`. Rust twin: `into_extraction_error`.
    private func send(to child: MootAIChild, timeoutSeconds: TimeInterval,
                      _ build: @Sendable (UInt64) -> MootAIProtocol.Request) async throws -> MootAIProtocol.Response {
        let arguments = configuration.workerArguments
        await child.host { $0.workerArguments = arguments }
        child.addMemoryOwner(TinyExtractionOperation.model)
        do {
            return try await child.exchange(model: TinyExtractionOperation.model, timeoutSeconds: timeoutSeconds,
                                            answersWork: true, build)
        } catch RuntimeFailure.cancelled {
            throw FactExtractionError.inferenceFailed("mootai request cancelled")
        } catch let failure as RuntimeFailure {
            throw FactExtractionError.unavailable("mootai: \(MootAIProtocol.runtimeFailureName(failure))")
        } catch let failure as MootAIFailure {
            throw FactExtractionError(mootAI: failure)
        }
    }

    /// `value` as a request payload.
    ///
    /// - Throws: `FactExtractionError.invalidRequest` when it does not encode.
    private static func payload<T: Encodable>(_ value: T) throws -> MootAIPayload {
        do { return try MootAIPayload(encoding: value) } catch {
            throw FactExtractionError.invalidRequest("Tiny request does not encode: \(error)")
        }
    }
}
#endif
