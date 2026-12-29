/// Reads the text of a JSON number as an exact whole number.
public enum JSONWholeNumber {
    private static let maxExponent: Int64 = 127

    /// The whole number that `text` writes, computed exactly from its decimal
    /// digits and exponent. Nothing rounds through a double.
    ///
    /// `text` is the ASCII bytes of one RFC 8259 number and nothing else, not
    /// even whitespace. `2.0`, `1.5e1` and `10e-1` are whole numbers; `-0` is 0.
    /// The number of digits is not limited.
    ///
    /// - Parameters:
    ///   - text: The number's bytes, such as `string.utf8`.
    ///   - range: The values the caller accepts, both bounds included.
    /// - Throws: `malformed` when `text` is not an RFC 8259 number; otherwise
    ///   `exponentTooLarge` when the written exponent is above 127 or below
    ///   -127, whatever the value; otherwise `fraction` when a non-zero digit
    ///   remains after the decimal point; otherwise `outOfRange` when the value
    ///   is outside `range`.
    public static func decode<Text: Collection>(
        _ text: Text,
        in range: ClosedRange<Int128>
    ) throws(JSONWholeNumberError) -> Int128 where Text.Element == UInt8 {
        var reader = ByteReader(text.makeIterator())
        var significand = Significand()
        var fractionDigits: Int64 = 0
        var exponent: Int64 = 0

        let isNegative = reader.take(UInt8(ascii: "-"))
        if !reader.take(UInt8(ascii: "0")) {
            _ = try reader.takeDigits { significand.append($0) }
        }
        if reader.take(UInt8(ascii: ".")) {
            fractionDigits = try reader.takeDigits { significand.append($0) }
        }
        if reader.take(UInt8(ascii: "e")) || reader.take(UInt8(ascii: "E")) {
            exponent = try reader.takeExponent()
        }
        guard reader.next == nil else { throw .malformed }
        guard exponent.magnitude <= maxExponent else { throw .exponentTooLarge }

        let magnitude = try significand.magnitude(scaledBy: exponent - fractionDigits)
        guard let value = signed(magnitude, isNegative: isNegative), range.contains(value) else {
            throw .outOfRange
        }
        return value
    }

    private static func signed(_ magnitude: UInt128, isNegative: Bool) -> Int128? {
        guard isNegative else { return Int128(exactly: magnitude) }
        guard magnitude <= Int128.min.magnitude else { return nil }
        return Int128(truncatingIfNeeded: 0 &- magnitude)
    }

    private struct ByteReader<Bytes: IteratorProtocol> where Bytes.Element == UInt8 {
        var bytes: Bytes
        var next: UInt8?

        init(_ bytes: Bytes) {
            self.bytes = bytes
            next = self.bytes.next()
        }

        mutating func take(_ byte: UInt8) -> Bool {
            guard next == byte else { return false }
            next = bytes.next()
            return true
        }

        mutating func takeDigits(_ body: (UInt8) -> Void) throws(JSONWholeNumberError) -> Int64 {
            var count: Int64 = 0
            while let byte = next, (UInt8(ascii: "0")...UInt8(ascii: "9")).contains(byte) {
                body(byte - UInt8(ascii: "0"))
                count += 1
                next = bytes.next()
            }
            guard count > 0 else { throw .malformed }
            return count
        }

        mutating func takeExponent() throws(JSONWholeNumberError) -> Int64 {
            let isNegative = take(UInt8(ascii: "-"))
            if !isNegative { _ = take(UInt8(ascii: "+")) }
            var exponent: Int64 = 0
            _ = try takeDigits { digit in
                if exponent <= JSONWholeNumber.maxExponent {
                    exponent = exponent * 10 + Int64(digit)
                }
            }
            return isNegative ? -exponent : exponent
        }
    }

    private struct Significand {
        private var stripped: UInt128? = 0
        private var trailingZeros: Int64 = 0

        init() {}

        mutating func append(_ digit: UInt8) {
            guard digit != 0 else {
                if stripped != 0 { trailingZeros += 1 }
                return
            }
            let places = trailingZeros + 1
            trailingZeros = 0
            guard let shifted = Self.shift(stripped, by: places) else {
                stripped = nil
                return
            }
            let (sum, overflow) = shifted.addingReportingOverflow(UInt128(digit))
            stripped = overflow ? nil : sum
        }

        func magnitude(scaledBy scale: Int64) throws(JSONWholeNumberError) -> UInt128 {
            guard stripped != 0 else { return 0 }
            let places = scale + trailingZeros
            guard places >= 0 else { throw .fraction }
            guard let result = Self.shift(stripped, by: places) else {
                throw .outOfRange
            }
            return result
        }

        private static func shift(_ value: UInt128?, by places: Int64) -> UInt128? {
            guard var result = value else { return nil }
            for _ in 0..<places {
                let (product, overflow) = result.multipliedReportingOverflow(by: 10)
                if overflow { return nil }
                result = product
            }
            return result
        }
    }
}
