#if os(macOS)
import CorpusKit
import Foundation
import ModelRuntimeKit

public final class ChildSpanEncoder: SpanEncoder {
    public let spec: EncoderModelSpec
    public let modelDirectory: URL
    public let computeUnit: ComputePlacement.Unit
    private let child: ChildModelExchange

    public init(spec: EncoderModelSpec, modelDirectory: URL, computeUnit: ComputePlacement.Unit,
                channel: any MootAIEncodeChannel) {
        self.spec = spec
        self.modelDirectory = modelDirectory
        self.computeUnit = computeUnit
        child = ChildModelExchange(model: spec.modelID, computeUnit: computeUnit, channel: channel)
    }

    public func encodeQuery(_ text: String) async throws -> [Float] {
        try await encode([text], kind: .query)[0]
    }

    public func encodeSpans(_ spans: [String]) async throws -> [[Float]] {
        guard !spans.isEmpty else { return [] }
        return try await encode(spans, kind: .span)
    }

    public func computePlacement() async -> ComputePlacement? {
        child.placement()
    }

    private func encode(_ texts: [String], kind: HostedTextKind) async throws -> [[Float]] {
        let model = spec.modelID
        let response = try await child.send(hosting: { [modelDirectory] in
            await $0.hostSpanEncoder(directory: modelDirectory)
        }) { id in
            MootAIProtocol.Request(protocolVersion: MootAIProtocol.version, requestID: id,
                                   encode: MootAIProtocol.EncodeRequest(model: model, textKind: kind, texts: texts))
        }
        guard let vectors = response.encoding?.vectors else {
            throw EncoderError.inferenceFailed("\(model): mootai answered no encoding")
        }
        guard vectors.count == texts.count else {
            throw EncoderError.inferenceFailed(
                "\(model): mootai answered \(vectors.count) vectors for \(texts.count) texts")
        }
        if let vector = vectors.first(where: { $0.count != spec.dim }) {
            throw EncoderError.inferenceFailed(
                "\(model): mootai answered a vector of \(vector.count) floats, expected \(spec.dim)")
        }
        return vectors
    }
}
#endif
