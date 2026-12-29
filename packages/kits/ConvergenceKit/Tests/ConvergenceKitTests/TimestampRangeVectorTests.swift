// TimestampRangeVectorTests.swift
//
// Decode and encode vectors for the `timestamp` wire payload. The payload is epoch
// seconds written as a JSON number. The decode rule is judged on the exact decimal
// value of the number as it is written, so no float is ever formed from it.
//
// Decode (through SyncWireJSON.decode, the path every wire site uses):
//   - first, an exponent whose magnitude, as written, is past 127 is refused with
//     "timestamp seconds exponent out of range", even when the value is zero;
//   - next, a number whose exact value is not an integer is refused with
//     "timestamp seconds must be an integer". This includes 4503599627370497.5,
//     which is refused and not rounded to a neighbouring integer;
//   - next, a whole number past 2^53 in magnitude is refused with
//     "timestamp seconds out of range";
//   - otherwise it decodes to the exact whole seconds. Integral spellings are
//     accepted: 1000, 1000.0, 1e3, 1E+3, 10e2, 1000e-3, and a fraction of any
//     length that is all zeros. -0 and -0.0 decode to 0.
//   The first failing step names the refusal.
//
// Encode (SyncValueBox over a Date):
//   - the interval is truncated toward zero to whole seconds;
//   - a non-finite interval, or one past 2^53 in magnitude, throws
//     EncodingError.invalidValue before any Int64 conversion.
//
// Every refusal is a DecodingError.dataCorrupted or an EncodingError.invalidValue,
// and its context debugDescription contains the message named above.
//
// The Rust port runs the same vectors in rust/tests/json_conformance_tests/timestamp_decode.rs and timestamp_unit_vectors.rs under
// the snake_case names. The three fixture-driven tests (timestampUnitWireAcceptsFixture,
// timestampUnitWireRefusesFixture, timestampUnitMillisTruncateToSeconds) read the shared
// timestamp-unit-vectors.json, and each has a Rust twin that reads the same file.
// encodeTruncatesTowardZero has no Rust twin, because it checks a fraction of a Swift
// Date and an i64 cannot carry a fraction. The whole-second truncation of milliseconds
// is covered by timestampUnitMillisTruncateToSeconds and its Rust twin, not by that test.

import Testing

@Suite("timestamp wire range vectors")
struct TimestampRangeVectorTests {

    // MARK: - Decode: accepted integral forms

    @Test("decodeAcceptsPlainInteger: 1000 decodes to 1000 seconds")
    func decodeAcceptsPlainInteger() throws {
        try expectSeconds("1000", 1000)
    }

    @Test("decodeAcceptsZeroFraction: 1000.0 decodes to 1000 seconds")
    func decodeAcceptsZeroFraction() throws {
        try expectSeconds("1000.0", 1000)
    }

    @Test("decodeAcceptsExponentForm: 1e3 decodes to 1000 seconds")
    func decodeAcceptsExponentForm() throws {
        try expectSeconds("1e3", 1000)
    }

    @Test("decodeAcceptsUpperCaseSignedExponent: 1E+3 decodes to 1000 seconds")
    func decodeAcceptsUpperCaseSignedExponent() throws {
        try expectSeconds("1E+3", 1000)
    }

    @Test("decodeAcceptsScaledMantissa: 10e2 decodes to 1000 seconds")
    func decodeAcceptsScaledMantissa() throws {
        try expectSeconds("10e2", 1000)
    }

    @Test("decodeAcceptsNegativeExponentIntegral: 1000e-3 decodes to 1 second")
    func decodeAcceptsNegativeExponentIntegral() throws {
        try expectSeconds("1000e-3", 1)
    }

    /// The exponent digits carry leading zeros, which do not count toward the
    /// exponent limit: this exponent is 3.
    @Test("decodeAcceptsLeadingZeroExponent: leading zeros in the exponent digits do not count")
    func decodeAcceptsLeadingZeroExponent() throws {
        try expectSeconds("1e0000000000000000000003", 1000)
    }

    @Test("decodeAcceptsLongZeroFraction: long zero digits preserve the whole value", arguments: [
        ("decodeAcceptsLongZeroFraction", "1000." + String(repeating: "0", count: 40), 1000.0),
        ("decodeAcceptsTenThousandZeroFraction", "1." + String(repeating: "0", count: 10_000), 1.0),
        ("decodeAcceptsZeroWithLongPaddedNegativeExponent", "-0e-" + String(repeating: "0", count: 10_000) + "127", 0.0),
    ])
    func decodeAcceptsLongZeroFraction(_ name: String, _ payload: String, _ expected: Double) throws {
        try expectSeconds(payload, expected)
    }

    @Test("decodeAcceptsNegativeZero: -0 decodes to 0 seconds")
    func decodeAcceptsNegativeZero() throws {
        try expectSeconds("-0", 0)
    }

    @Test("decodeAcceptsNegativeZeroFloat: -0.0 decodes to 0 seconds")
    func decodeAcceptsNegativeZeroFloat() throws {
        try expectSeconds("-0.0", 0)
    }

    /// The exponent is 127, which is at the limit and not past it. The value is zero.
    @Test("decodeAcceptsZeroAtExponentLimit: 0e127 decodes to 0 seconds")
    func decodeAcceptsZeroAtExponentLimit() throws {
        try expectSeconds("0e127", 0)
    }

    @Test("decodeAcceptsUpperBound: 2^53 decodes to 9007199254740992 seconds")
    func decodeAcceptsUpperBound() throws {
        try expectSeconds("9007199254740992", 9007199254740992)
    }

    @Test("decodeAcceptsLowerBound: -2^53 decodes to -9007199254740992 seconds")
    func decodeAcceptsLowerBound() throws {
        try expectSeconds("-9007199254740992", -9007199254740992)
    }

    @Test("decodeAcceptsUpperBoundFloatForm: 9007199254740992.000 decodes to 2^53 seconds")
    func decodeAcceptsUpperBoundFloatForm() throws {
        try expectSeconds("9007199254740992.000", 9007199254740992)
    }

    @Test("decodeAcceptsUpperBoundExponentForm: 9.007199254740992e15 decodes to 2^53 seconds")
    func decodeAcceptsUpperBoundExponentForm() throws {
        try expectSeconds("9.007199254740992e15", 9007199254740992)
    }

    /// The rule is judged when the object closes, so a payload member written before
    /// the kind member is judged the same way.
    @Test("decodeAcceptsPayloadBeforeKind: the payload member may come before the kind member")
    func decodeAcceptsPayloadBeforeKind() throws {
        let seconds = try decodeWire(#"{"payload":1e3,"kind":"timestamp"}"#)
        #expect(seconds == 1000,
                "payload before kind decoded to \(String(describing: seconds)), expected 1000")
    }
}
