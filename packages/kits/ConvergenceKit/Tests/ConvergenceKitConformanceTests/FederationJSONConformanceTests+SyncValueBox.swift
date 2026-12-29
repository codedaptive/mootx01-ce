import Testing
import Foundation
import SubstrateTypes
import ConvergenceKit

extension FederationJSONConformanceTests {
    // MARK: - SyncValueBox

    /// Text value encodes as adjacently-tagged: {"kind":"text","payload":"hello"}.
    @Test("SyncValueBox text encodes adjacently-tagged")
    func syncValueBoxText() throws {
        let box = SyncValueBox(.text("hello"))
        let json = try JSONEncoder().encode(box)
        let dict = try JSONSerialization.jsonObject(with: json) as! [String: Any]
        #expect(dict["kind"] as? String == "text")
        #expect(dict["payload"] as? String == "hello")
    }

    /// Null value encodes without payload (Rust serde omits content
    /// for unit variants).
    @Test("SyncValueBox null encodes without payload key")
    func syncValueBoxNull() throws {
        let box = SyncValueBox(.null)
        let json = try JSONEncoder().encode(box)
        let dict = try JSONSerialization.jsonObject(with: json) as! [String: Any]
        #expect(dict["kind"] as? String == "null")
        #expect(dict["payload"] == nil)
    }

    /// Int value encodes as adjacently-tagged with numeric payload.
    @Test("SyncValueBox int encodes adjacently-tagged")
    func syncValueBoxInt() throws {
        let box = SyncValueBox(.int(42))
        let json = try JSONEncoder().encode(box)
        let dict = try JSONSerialization.jsonObject(with: json) as! [String: Any]
        #expect(dict["kind"] as? String == "int")
        #expect(dict["payload"] as? Int == 42)
    }

    /// Timestamp encodes as epoch seconds (Int64), not Date.
    @Test("SyncValueBox timestamp encodes as epoch seconds")
    func syncValueBoxTimestamp() throws {
        let date = Date(timeIntervalSince1970: 1_700_000_000)
        let box = SyncValueBox(.timestamp(date))
        let json = try JSONEncoder().encode(box)
        let dict = try JSONSerialization.jsonObject(with: json) as! [String: Any]
        #expect(dict["kind"] as? String == "timestamp")
        #expect(dict["payload"] as? Int == 1_700_000_000)
    }

    /// Blob encodes as a JSON array of UInt8, matching Rust's Vec<u8>.
    @Test("SyncValueBox blob encodes as byte array")
    func syncValueBoxBlob() throws {
        let box = SyncValueBox(.blob(Data([0xCA, 0xFE])))
        let json = try JSONEncoder().encode(box)
        let dict = try JSONSerialization.jsonObject(with: json) as! [String: Any]
        #expect(dict["kind"] as? String == "blob")
        let bytes = dict["payload"] as? [Int]
        #expect(bytes == [202, 254])
    }

    /// HLC payload encodes as a nested object with camelCase fields.
    @Test("SyncValueBox hlc encodes nested PackedHLC")
    func syncValueBoxHLC() throws {
        let hlc = HLC(physicalTime: 500, logicalCount: 1, nodeID: 2)
        let box = SyncValueBox(.hlc(hlc))
        let json = try JSONEncoder().encode(box)
        let dict = try JSONSerialization.jsonObject(with: json) as! [String: Any]
        #expect(dict["kind"] as? String == "hlc")
        let nested = dict["payload"] as? [String: Any]
        #expect(nested?["physicalTime"] as? Int == 500)
        #expect(nested?["nodeID"] as? Int == 2)
    }

    /// Round-trip: decode a Rust-produced SyncValueBox array covering
    /// text, int, null, bool, bitmap, float, and timestamp (seven types).
    @Test("SyncValueBox round-trips Rust golden JSON for common types")
    func syncValueBoxDecodeRustGolden() throws {
        let golden = """
        [{"kind":"text","payload":"hello"},{"kind":"int","payload":42},{"kind":"null"},{"kind":"bool","payload":true},{"kind":"bitmap","payload":255},{"kind":"float","payload":3.14},{"kind":"timestamp","payload":1700000000}]
        """
        let boxes = try JSONDecoder().decode([SyncValueBox].self, from: Data(golden.utf8))
        #expect(boxes.count == 7)
        #expect(boxes[0].asTypedValue == .text("hello"))
        #expect(boxes[1].asTypedValue == .int(42))
        #expect(boxes[2].asTypedValue == .null)
        #expect(boxes[3].asTypedValue == .bool(true))
        #expect(boxes[4].asTypedValue == .bitmap(255))
        #expect(boxes[5].asTypedValue == .float(3.14))
        #expect(boxes[6].asTypedValue == .timestamp(Date(timeIntervalSince1970: 1_700_000_000)))
    }
}
