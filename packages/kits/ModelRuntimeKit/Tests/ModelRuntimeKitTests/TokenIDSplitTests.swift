import Testing
import ModelRuntimeKit

/// One row: a form, the ids it splits, and the planes it must return, or nil
/// when the call must throw `RuntimeFailure.inferenceFailed`.
struct TokenIDSplitRow: Sendable, CustomTestStringConvertible {
    let form: TokenIDSplit
    let ids: [Int]
    let planes: [[UInt16]]?
    var testDescription: String { "\(form) \(ids)" }
}

// The Rust twin `token_id_split_digits` carries the same vectors.
@Test(arguments: [
    TokenIDSplitRow(form: .hiLo, ids: [0], planes: [[0], [0]]),
    TokenIDSplitRow(form: .hiLo, ids: [255], planes: [[0], [255]]),
    TokenIDSplitRow(form: .hiLo, ids: [256], planes: [[1], [0]]),
    TokenIDSplitRow(form: .hiLo, ids: [119_546], planes: [[466], [250]]),
    TokenIDSplitRow(form: .hiLo, ids: [250_001], planes: [[976], [145]]),
    TokenIDSplitRow(form: .hiLo, ids: [524_287], planes: [[2047], [255]]),
    TokenIDSplitRow(form: .hiLo, ids: [524_288], planes: nil),
    TokenIDSplitRow(form: .hiLo, ids: [-1], planes: nil),
    TokenIDSplitRow(form: .base64, ids: [0], planes: [[0], [0], [0]]),
    TokenIDSplitRow(form: .base64, ids: [255], planes: [[0], [3], [63]]),
    TokenIDSplitRow(form: .base64, ids: [256], planes: [[0], [4], [0]]),
    TokenIDSplitRow(form: .base64, ids: [119_546], planes: [[29], [11], [58]]),
    TokenIDSplitRow(form: .base64, ids: [250_001], planes: [[61], [2], [17]]),
    TokenIDSplitRow(form: .base64, ids: [8_388_607], planes: [[2047], [63], [63]]),
    TokenIDSplitRow(form: .base64, ids: [8_388_608], planes: nil),
    TokenIDSplitRow(form: .base64, ids: [-1], planes: nil),
    TokenIDSplitRow(form: .hiLo, ids: [0, 256, 119_546], planes: [[0, 1, 466], [0, 0, 250]]),
    TokenIDSplitRow(form: .hiLo, ids: [1, 524_288], planes: nil),
])
func tokenIDSplitDigits(_ row: TokenIDSplitRow) throws {
    guard let planes = row.planes else {
        #expect(throws: RuntimeFailure.inferenceFailed) { try row.form.digits(row.ids) }
        return
    }
    #expect(try row.form.digits(row.ids) == planes)
}
