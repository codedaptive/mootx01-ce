#if os(macOS) && canImport(CoreAI)
import FactExtractionKit
import Foundation
import ModelRuntimeKit

/// The Tiny extractor's operation on the mootai wire (FACTEXTRACTIONKIT_SPEC
/// § Models in the mootai child): the `extraction` and `shapedPrompt`
/// requests, answered by the NuExtract engine the child's host holds
/// (`TinyHostedEngine`), loaded on its first request.
public enum TinyExtractionOperation {
    /// The Tiny extractor's model name: its load state's, its memory owner's,
    /// and the one its requests name.
    public static let model = "nuextract"

    /// The operation over the engine `extractor` configures; with none, every
    /// request is refused `modelOff` and the model is recorded off.
    public static func operation(extractor: CoreAINuExtractWorkerConfiguration?) -> MootAIOperation {
        MootAIOperation(
            name: "extraction",
            serves: { $0.extraction != nil || $0.shapedPrompt != nil },
            unit: { _, host in
                await host.unit(for: model, preferring: extractor?.preferredUnit.modelComputeUnit ?? .gpu)
            },
            answer: { request, host in await answer(request, host: host, extractor: extractor) })
    }

    /// What a request asks of the engine.
    private enum Work: Sendable {
        case extraction(FactExtractionRequest)
        case shapedPrompt(ShapedPrompt)
    }

    private static func answer(_ request: MootAIProtocol.Request, host: ModelHost,
                               extractor: CoreAINuExtractWorkerConfiguration?) async -> MootAIProtocol.Response {
        let id = request.requestID
        guard let extractor else {
            await host.record(model, failure: ModelHostError.notHosted(model))
            return .failure(requestID: id, error: "mootai hosts no NuExtract engine", errorCode: "modelOff")
        }
        guard await host.unit(for: model, preferring: extractor.preferredUnit.modelComputeUnit) != nil else {
            let status = await host.loadStates().first { $0.model == model }
            return await MootAIWire.failure(id, model: model, ModelHostError.unavailable(
                model: model, state: status?.state ?? .off, reason: status?.reason), host: host)
        }
        let engine: TinyHostedEngine
        do { engine = try await TinyHostedEngine.hosted(on: host, configuration: extractor) } catch {
            return await MootAIWire.failure(id, model: model, error, host: host)
        }
        let work: Work
        do { work = try decoded(request) } catch {
            return .failure(requestID: id, error: "malformed Tiny request payload: \(error)", errorCode: "invalidRequest")
        }
        if case .shapedPrompt(let shaped) = work, shaped.prompt.isEmpty || shaped.maximumInputTokens <= 0
            || shaped.maximumChunks <= 0 || shaped.maximumFacts <= 0 {
            return .failure(requestID: id, error: "empty shaped prompt or work bound", errorCode: "invalidRequest")
        }
        do { try await engine.loaded(on: host) } catch RuntimeFailure.resourceDenied {
            return .failure(requestID: id, error: "a compile ahead holds the Tiny load claim", errorCode: "waiting")
        } catch {
            return await MootAIWire.failure(id, model: model, error, host: host)
        }
        do {
            return try await engine.recording(on: host) { try await served(work, id: id, by: $0) }
        } catch let refused as ModelEngineRefusal {
            return await MootAIWire.failure(id, model: model, refused, host: host)
        } catch {
            return .failure(requestID: id, error: String(describing: error),
                            errorCode: (error as? FactExtractionError)?.code)
        }
    }

    /// The request's one payload, decoded.
    private static func decoded(_ request: MootAIProtocol.Request) throws -> Work {
        if let extraction = request.extraction { return .extraction(try extraction.decode(FactExtractionRequest.self)) }
        return .shapedPrompt(try (request.shapedPrompt ?? .null).decode(ShapedPrompt.self))
    }

    private static func served(_ work: Work, id: UInt64, by engine: CoreAINuExtractInlineFactExtractor)
        async throws -> MootAIProtocol.Response {
        switch work {
        case .extraction(let sent):
            return try .success(requestID: id, result: await engine.extract(sent))
        case .shapedPrompt(let shaped):
            let budget = FactWorkBudget(maximumInputTokens: shaped.maximumInputTokens,
                maximumChunks: shaped.maximumChunks, maximumFacts: shaped.maximumFacts,
                deadlineUnixMilliseconds: shaped.deadlineUnixMilliseconds)
            return .rawSuccess(requestID: id, output: try await engine.generatePrompt(shaped.prompt, budget: budget))
        }
    }
}
#endif
