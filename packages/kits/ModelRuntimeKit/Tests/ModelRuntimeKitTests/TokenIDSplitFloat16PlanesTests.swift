import Testing
import ModelRuntimeKit

/// One row: a form, the ids it splits, and the Float16 planes it must return,
/// or nil when the call must throw `RuntimeFailure.inferenceFailed`.
struct TokenIDSplitFloat16PlanesRow: Sendable, CustomTestStringConvertible {
    let form: TokenIDSplit
    let ids: [Int]
    let planes: [[Float16]]?
    var testDescription: String { "\(form) \(ids)" }
}

@Suite struct TokenIDSplitFloat16PlanesTests {
    // The Rust twin token_id_split_float16_planes carries the same vectors.
    // hiLo [53] fails under a bitPattern conversion, which yields 53 * 2^-24.
    @Test(arguments: [
        TokenIDSplitFloat16PlanesRow(form: .hiLo, ids: [0], planes: [[0], [0]]),
        TokenIDSplitFloat16PlanesRow(form: .hiLo, ids: [53], planes: [[0], [53]]),
        TokenIDSplitFloat16PlanesRow(form: .hiLo, ids: [119_546], planes: [[466], [250]]),
        TokenIDSplitFloat16PlanesRow(form: .hiLo, ids: [524_287], planes: [[2047], [255]]),
        TokenIDSplitFloat16PlanesRow(form: .hiLo, ids: [524_288], planes: nil),
        TokenIDSplitFloat16PlanesRow(form: .hiLo, ids: [-1], planes: nil),
        TokenIDSplitFloat16PlanesRow(form: .hiLo, ids: [], planes: [[], []]),
        TokenIDSplitFloat16PlanesRow(form: .hiLo, ids: [0, 256, 119_546], planes: [[0, 1, 466], [0, 0, 250]]),
        TokenIDSplitFloat16PlanesRow(form: .hiLo, ids: [1, 524_288], planes: nil),
        TokenIDSplitFloat16PlanesRow(form: .base64, ids: [0], planes: [[0], [0], [0]]),
        TokenIDSplitFloat16PlanesRow(form: .base64, ids: [250_001], planes: [[61], [2], [17]]),
        TokenIDSplitFloat16PlanesRow(form: .base64, ids: [8_388_607], planes: [[2047], [63], [63]]),
        TokenIDSplitFloat16PlanesRow(form: .base64, ids: [8_388_608], planes: nil),
        TokenIDSplitFloat16PlanesRow(form: .base64, ids: [-1], planes: nil),
        TokenIDSplitFloat16PlanesRow(form: .base64, ids: [], planes: [[], [], []]),
    ])
    func tokenIDSplitFloat16Planes(_ row: TokenIDSplitFloat16PlanesRow) throws {
        guard let planes = row.planes else {
            #expect(throws: RuntimeFailure.inferenceFailed) { try row.form.float16Planes(row.ids) }
            return
        }
        #expect(try row.form.float16Planes(row.ids) == planes)
    }
}
