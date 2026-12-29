// ShapeLadder.swift
//
// The shapes one Core AI encoder asset carries, and the plan that cuts a
// batch into chunks of them (ADR-028 E3). Why the shapes are fixed:
// `InferenceShape.swift`.

import CorpusKit

/// The shapes one asset carries, and the plan that cuts a batch into
/// chunks of them.
struct ShapeLadder: Equatable, Sendable {

    /// One planned chunk: the indices of the inputs it carries, in token
    /// count order, and the shape it runs on.
    struct Chunk: Equatable {
        let indices: [Int]
        let shape: InferenceShape
    }

    /// The shapes, shortest first and fewest rows first within a length,
    /// each once: the order the pick rule reads them in.
    let shapes: [InferenceShape]

    /// What the asset's function names carry before `r<rows>_l<length>`:
    /// empty for a one-asset export, `embed_` or `encode_` for the two
    /// assets of a two-asset export.
    let prefix: String

    /// The ladder an asset's function names describe: the names that start
    /// with `prefix`, read as shapes once it is stripped. Names without the
    /// prefix, or not a shape after it, are ignored.
    ///
    /// - Throws: `EncoderError.loadFailed` when no name is a shape.
    init(entrypointNames: [String], prefix: String = "") throws {
        let parsed = Set(entrypointNames.compactMap { name in
            name.hasPrefix(prefix) ? InferenceShape(entrypointName: String(name.dropFirst(prefix.count))) : nil
        })
        guard !parsed.isEmpty else {
            throw EncoderError.loadFailed(
                "no \(prefix)r<rows>_l<length> entrypoint among \(entrypointNames.sorted()) (an asset exported before the fp16 ladder export)")
        }
        self.init(shapes: Array(parsed), prefix: prefix)
    }

    /// The ladder of these shapes, in any order, whose functions carry
    /// `prefix`.
    init(shapes: [InferenceShape], prefix: String = "") {
        self.shapes = Array(Set(shapes)).sorted { ($0.length, $0.rows) < ($1.length, $1.rows) }
        self.prefix = prefix
    }

    /// The asset function that runs `shape`: the prefix, then the shape's
    /// `r<rows>_l<length>`.
    func entrypointName(for shape: InferenceShape) -> String { prefix + shape.entrypointName }

    /// The smallest shape: the one the model is probed with at load.
    var smallest: InferenceShape { shapes[0] }

    /// The most rows any shape carries.
    var maxRows: Int { shapes.map(\.rows).max()! }

    /// The most positions any shape carries: the longest input the asset
    /// can take.
    var maxLength: Int { shapes.map(\.length).max()! }

    /// The smallest shape holding `rows` inputs of up to `length` positions,
    /// or nil when none does. Smallest is the shortest length that fits,
    /// then the fewest rows (the spec's pick rule, SPEC-COREAI-PREPARE Part
    /// 5): a lone input of 65 to 128 positions takes 16×128, not 1×512, so
    /// the long shape is kept for inputs above 256 positions.
    func shape(holding rows: Int, length: Int) -> InferenceShape? {
        shapes.first { $0.rows >= rows && $0.length >= length }
    }

    /// The most inputs of up to `length` positions one chunk can carry: the
    /// largest row count among the shapes long enough. 0 when no shape is.
    func capacity(forLength length: Int) -> Int {
        shapes.filter { $0.length >= length }.map(\.rows).max() ?? 0
    }

    /// Cut inputs of `tokenCounts` positions into chunks, each on the
    /// smallest shape that holds it. The inputs are visited in token count
    /// order (ties in input order) so short inputs ride together; a chunk
    /// closes when the next input, being longer, would need a shape that
    /// cannot carry the chunk's row count: for the product's six shapes,
    /// spans up to 128 positions ride 64 to a chunk, rerank pairs up to 256
    /// ride 16 to a chunk, and an input above 256 positions rides alone on
    /// 1×512. A count of 0 (text with no tokens) is planned as 1 position so
    /// its row has a position for the model to read.
    ///
    /// - Throws: `EncoderError.inferenceFailed` when an input is longer than
    ///   the asset's longest shape.
    func plan(tokenCounts: [Int]) throws -> [Chunk] {
        let order = tokenCounts.indices.sorted { (tokenCounts[$0], $0) < (tokenCounts[$1], $1) }
        var chunks: [Chunk] = []
        var current: [Int] = []
        var currentLength = 0
        func close() {
            // Every input in `current` fit a shape when it was added, so the
            // smallest holding shape exists.
            if let shape = shape(holding: current.count, length: currentLength) {
                chunks.append(Chunk(indices: current, shape: shape))
            }
            current = []
            currentLength = 0
        }
        for index in order {
            let length = max(1, tokenCounts[index])
            guard length <= maxLength else {
                throw EncoderError.inferenceFailed(
                    "an input of \(length) positions exceeds the asset's longest shape (\(maxLength))")
            }
            if !current.isEmpty, current.count + 1 > capacity(forLength: length) {
                close()
            }
            current.append(index)
            currentLength = length
        }
        if !current.isEmpty { close() }
        return chunks
    }

    /// Run `items` in planned chunks and return one result per item in
    /// input order. `run` gets one chunk's items and the shape to pad them
    /// onto, and returns the chunk's results in the chunk's order.
    ///
    /// - Throws: what `plan` or `run` throws, or `EncoderError.inferenceFailed`
    ///   when a chunk returns a different number of results than it was given.
    func runPlanned<Item, Result>(
        _ items: [Item], tokenCount: (Item) -> Int,
        run: ([Item], InferenceShape) async throws -> [Result]
    ) async throws -> [Result] {
        var out = [Result?](repeating: nil, count: items.count)
        for chunk in try plan(tokenCounts: items.map(tokenCount)) {
            let results = try await run(chunk.indices.map { items[$0] }, chunk.shape)
            guard results.count == chunk.indices.count else {
                throw EncoderError.inferenceFailed(
                    "a chunk of \(chunk.indices.count) inputs returned \(results.count) results")
            }
            for (offset, index) in chunk.indices.enumerated() {
                out[index] = results[offset]
            }
        }
        // The chunks partition the indices, so every slot is filled.
        return out.map { $0! }
    }
}
