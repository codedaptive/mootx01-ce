// MatrixF+WireTests.swift

import Testing
@testable import SubstrateTypes

extension MatrixFTests {

    @Test("wire rejects short and long payloads", arguments: [0, 1727, 1729])
    func wireLengthMismatch(length: Int) {
        #expect(throws: MatrixWireError.lengthMismatch) {
            _ = try MatrixF.readWire([UInt8](repeating: 0, count: length))
        }
    }

    @Test("wire encoding round-trips, including negative and large cells")
    func wireRoundTrip() throws {
        var m = MatrixF()
        m[0, 0] = 42
        m[35, 5] = -7
        m[17, 3] = 1_000_000
        var bytes = [UInt8]()
        m.writeWire(into: &bytes)
        #expect(bytes.count == MatrixF.wireBytes)
        let back = try MatrixF.readWire(bytes)
        #expect(back == m)
    }
}
