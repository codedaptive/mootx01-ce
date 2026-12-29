// Shared test setup for the TimestampRangeVectorTests files: the refusal messages and the wire decode and encode helpers.
import Foundation
import Testing
import ConvergenceKit
import PersistenceKit

// MARK: - Helpers

/// The three refusal messages of the decode rule, as the decoder reports them.
enum RefusalMessage {
    static let notInteger = "timestamp seconds must be an integer"
    static let outOfRange = "timestamp seconds out of range"
    static let exponentOutOfRange = "timestamp seconds exponent out of range"
}

/// The `timestamp` wire object with `payload` written into it as-is, so a vector
/// names the exact number text a peer sends.
private func wireJSON(_ payload: String) -> String {
    #"{"kind":"timestamp","payload":\#(payload)}"#
}

/// Decodes one whole SyncValueBox JSON text and returns the epoch seconds of the
/// decoded timestamp. Returns nil, with an issue recorded, if the box is not a timestamp.
func decodeWire(_ json: String) throws -> Double? {
    let box = try SyncWireJSON.decode(SyncValueBox.self, from: Data(json.utf8))
    guard case .timestamp(let date) = box.payload else {
        Issue.record("\(json) decoded to kind \(box.kind), not timestamp")
        return nil
    }
    return date.timeIntervalSince1970
}

/// Decodes a timestamp payload and checks the epoch seconds it yields.
func expectSeconds(_ payload: String, _ expected: Double) throws {
    let seconds = try decodeWire(wireJSON(payload))
    #expect(seconds == expected,
            "payload \(payload) decoded to \(String(describing: seconds)), expected \(expected)")
}

/// Asserts that decoding `payload` throws a DecodingError.dataCorrupted whose context
/// debugDescription contains `message`.
func expectDecodeRefusal(_ payload: String, containing message: String) {
    do {
        let seconds = try decodeWire(wireJSON(payload))
        Issue.record("payload \(payload) must be refused, but decoded to \(String(describing: seconds))")
    } catch DecodingError.dataCorrupted(let context) {
        #expect(context.debugDescription.contains(message),
                "payload \(payload) was refused with \"\(context.debugDescription)\", expected it to contain \"\(message)\"")
    } catch {
        Issue.record("payload \(payload) must be refused as DecodingError.dataCorrupted, got \(error)")
    }
}

/// Encodes one timestamp through SyncValueBox and returns the whole wire object as text.
/// The keys are sorted, because JSONEncoder does not keep one key order from call to
/// call, and the vectors compare the whole text.
func encodedWire(_ date: Date) throws -> String {
    let encoder = JSONEncoder()
    encoder.outputFormatting = [.sortedKeys]
    let data = try encoder.encode(SyncValueBox(.timestamp(date)))
    return String(decoding: data, as: UTF8.self)
}
