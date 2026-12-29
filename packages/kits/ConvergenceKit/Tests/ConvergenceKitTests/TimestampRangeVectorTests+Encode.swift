import Foundation
import Testing
import ConvergenceKit
import PersistenceKit

extension TimestampRangeVectorTests {
    // MARK: - Encode

    /// Seconds at the bound and inside it encode as the exact integer text, with no
    /// fraction and no exponent. The whole wire object is compared, so the kind and
    /// the payload text are both pinned.
    @Test("encodeAcceptsTheBoundary: 2^53 seconds, -2^53 seconds and 1000 seconds encode as exact integer text")
    func encodeAcceptsTheBoundary() throws {
        let vectors: [(seconds: Double, payload: String)] = [
            (0x1p53, "9007199254740992"),
            (-0x1p53, "-9007199254740992"),
            (1000, "1000"),
        ]
        for vector in vectors {
            let wire = try encodedWire(Date(timeIntervalSince1970: vector.seconds))
            #expect(wire == #"{"kind":"timestamp","payload":\#(vector.payload)}"#,
                    "seconds \(vector.seconds) encoded as \(wire), expected payload \(vector.payload)")
        }
    }

    /// Each interval past 2^53 in magnitude throws EncodingError.invalidValue with the
    /// range message. A non-finite interval also throws EncodingError; its message is
    /// not pinned here (see ConvergenceKitNarrowingGuardTests.nonFiniteIntervalThrows).
    ///
    /// Swift cannot form 2^53 + 1 as a Date, because it rounds to 2^53, so the
    /// smallest out-of-range interval here is 2^53 + 2.
    @Test("encodeRefusesOutOfRange: a whole part past 2^53 and a non-finite interval throw EncodingError")
    func encodeRefusesOutOfRange() {
        let outOfRange: [Double] = [
            0x1p53 + 2,
            -(0x1p53 + 2),
            9223372036854774784.0,
            -0x1p63,
            0x1p63,
        ]
        for seconds in outOfRange {
            expectEncodeRefusal(Date(timeIntervalSince1970: seconds), containing: RefusalMessage.outOfRange)
        }
        for seconds in [Double.nan, Double.infinity, -Double.infinity] {
            expectEncodeRefusal(Date(timeIntervalSince1970: seconds), containing: nil)
        }
    }

    /// A fractional interval encodes its whole part, rounded toward zero, so -0.5
    /// encodes as 0 and -1000.5 as -1000.
    @Test("encodeTruncatesTowardZero: a fractional interval encodes its whole part, rounded toward zero")
    func encodeTruncatesTowardZero() throws {
        let vectors: [(seconds: Double, payload: String)] = [
            (1000.5, "1000"),
            (-0.5, "0"),
            (-1000.5, "-1000"),
        ]
        for vector in vectors {
            let wire = try encodedWire(Date(timeIntervalSince1970: vector.seconds))
            #expect(wire == #"{"kind":"timestamp","payload":\#(vector.payload)}"#,
                    "seconds \(vector.seconds) encoded as \(wire), expected payload \(vector.payload)")
        }
    }
}

/// Asserts that encoding a timestamp of `date` throws EncodingError.invalidValue.
/// When `message` is given, the context debugDescription must contain it.
private func expectEncodeRefusal(_ date: Date, containing message: String?) {
    do {
        let wire = try JSONEncoder().encode(SyncValueBox(.timestamp(date)))
        Issue.record("interval \(date.timeIntervalSince1970) must be refused, but encoded as \(String(decoding: wire, as: UTF8.self))")
    } catch EncodingError.invalidValue(_, let context) {
        if let message {
            #expect(context.debugDescription.contains(message),
                    "debugDescription was \"\(context.debugDescription)\", expected it to contain \"\(message)\"")
        }
    } catch {
        Issue.record("interval \(date.timeIntervalSince1970) must be refused as EncodingError.invalidValue, got \(error)")
    }
}
