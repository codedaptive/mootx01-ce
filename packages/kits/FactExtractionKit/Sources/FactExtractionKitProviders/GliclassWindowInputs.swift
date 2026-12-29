import FactExtractionKit
import ModelRuntimeKit

struct GliclassWindowInputs: Equatable {
    let ids: [Int32]
    let realTokens: Int
    let segments: [Int32]
    let pool: [Float]
    let textMask: [Float16]?

    func hiLo() throws -> (hi: [Float16], lo: [Float16]) {
        let planes = try TokenIDSplit.hiLo.float16Planes(ids.map { Int($0) })
        return (planes[0], planes[1])
    }

    var float16Segments: [Float16] { segments.map { Float16($0) } }

    init(window: GliclassWindow, shape: GliclassRuntimeShape, pad: Int32, textFeatures: Bool) throws {
        let length = shape.sequenceLength, capacity = shape.labelCapacity, count = window.ids.count
        guard count <= length, window.labelSpans.count <= capacity else { throw RuntimeFailure.inferenceFailed }
        ids = window.ids + Array(repeating: pad, count: length - count)
        realTokens = count
        segments = (0..<length).map { Int32($0 >= window.separator ? 1 : 0) }
        textMask = textFeatures ? (0..<length).map { (window.separator..<count).contains($0) ? 1 : 0 } : nil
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
