import ModelRuntimeKit

/// One window's padded inputs at a shape: `[1, sequenceLength]` ids and
/// segments, the count of real tokens, and a `[1, labelCapacity, sequenceLength]`
/// pooling matrix whose unused rows stay zero, so a request with fewer labels
/// adds none to the prompt.
struct LatticeWindowInputs: Equatable {
    let ids: [Int32]
    let realTokens: Int
    let segments: [Int32]
    /// First-token or average pooling over each label's span, as the shape declares.
    let pool: [Float]

    /// `[1, sequenceLength]`: 1 for each real token, then 0 over the padding.
    var attentionMask: [Int32] {
        Array(repeating: 1, count: realTokens) + Array(repeating: 0, count: ids.count - realTokens)
    }

    /// - Throws: `RuntimeFailure.inferenceFailed` when the window does not fit the shape.
    init(window: LatticeClassifierWindow, shape: LatticeClassifierShape) throws {
        let length = shape.sequenceLength, capacity = shape.labelCapacity, count = window.ids.count
        guard count <= length, window.labelSpans.count <= capacity else { throw RuntimeFailure.inferenceFailed }
        ids = window.ids + Array(repeating: LatticePromptEncoder.padTokenID, count: length - count)
        realTokens = count
        segments = (0..<length).map { Int32($0 >= window.separator ? 1 : 0) }
        var pool = [Float](repeating: 0, count: capacity * length)
        for (row, span) in window.labelSpans.enumerated() {
            switch shape.classTokenPooling {
            case .first:
                pool[row * length + span.lowerBound] = 1
            case .average:
                for position in span { pool[row * length + position] = 1 / Float(span.count) }
            }
        }
        self.pool = pool
    }
}
