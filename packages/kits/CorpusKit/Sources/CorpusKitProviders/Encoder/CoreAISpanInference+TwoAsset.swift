import CorpusKit

extension CoreAISpanInference {

    func pooled(for batch: HiLoBatchInputs) async throws -> [[Float]] {
        guard case let .twoAsset(embed, encode) = models else {
            throw EncoderError.inferenceFailed("\(modelID): the hi/lo inputs need the two-asset span encoder")
        }
        let embedded = try await embed.run(
            shape: batch.shape,
            inputs: [Self.inputHiName: .float16(batch.hi), Self.inputLoName: .float16(batch.lo)])
        guard embedded.shape.first == batch.shape.rows, embedded.shape.last == batch.shape.length else {
            throw EncoderError.inferenceFailed(
                "\(modelID): '\(Self.embeddingsName)' is \(embedded.shape) for shape \(batch.shape)")
        }
        let pooled = try await encode.run(
            shape: batch.shape,
            inputs: [Self.embeddingsName: .float16Tensor(embedded.values.map { Float16($0) }, shape: embedded.shape),
                     Self.attentionMaskName: .float16(batch.mask)])
        return try realRows(of: pooled, rows: batch.rows, shape: batch.shape)
    }
}
