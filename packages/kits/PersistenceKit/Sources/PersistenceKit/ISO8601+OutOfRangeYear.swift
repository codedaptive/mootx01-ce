extension ISO8601 {
    package static func isOutOfRangeYearText(_ string: String) -> Bool {
        var instant = ExpandedYearInstant(string)
        return instant.isOutOfRange()
    }
}

private struct ExpandedYearInstant {
    private let bytes: [UInt8]
    private var index = 0

    init(_ text: String) {
        bytes = Array(text.utf8)
    }

    mutating func isOutOfRange() -> Bool {
        guard let negative = sign() else { return false }
        let year = digits(limit: .max)
        guard year.count >= 5 || (year.count == 4 && negative) else { return false }
        let yearModulo400 = year.reduce(0) { ($0 * 10 + $1) % 400 }
        guard date(yearModulo400: yearModulo400), time(), fraction(), zone(), index == bytes.count else { return false }
        return !Self.isWithinCodecRange(year: year, negative: negative)
    }

    private mutating func sign() -> Bool? {
        if take("+") { return false }
        if take("-") { return true }
        return nil
    }

    private mutating func date(yearModulo400: Int) -> Bool {
        guard take("-"), let month = number(width: 2, in: 1...12), take("-") else { return false }
        return number(width: 2, in: 1...ISO8601.daysInMonth(month, year: yearModulo400)) != nil
    }

    private mutating func time() -> Bool {
        guard take("T"), number(width: 2, in: 0...23) != nil, take(":") else { return false }
        return number(width: 2, in: 0...59) != nil && take(":") && number(width: 2, in: 0...59) != nil
    }

    private mutating func fraction() -> Bool {
        guard take(".") else { return true }
        return !digits(limit: .max).isEmpty
    }

    private mutating func zone() -> Bool {
        if take("Z") { return true }
        guard take("+") || take("-"), number(width: 2, in: 0...23) != nil, take(":") else { return false }
        return number(width: 2, in: 0...59) != nil
    }

    private mutating func take(_ ascii: Unicode.Scalar) -> Bool {
        guard index < bytes.count, bytes[index] == UInt8(ascii: ascii) else { return false }
        index += 1
        return true
    }

    private mutating func digits(limit: Int) -> [Int] {
        let start = index
        while index < bytes.count, index - start < limit, (UInt8(ascii: "0")...UInt8(ascii: "9")).contains(bytes[index]) {
            index += 1
        }
        return bytes[start..<index].map { Int($0 - UInt8(ascii: "0")) }
    }

    private mutating func number(width: Int, in range: ClosedRange<Int>) -> Int? {
        let found = digits(limit: width)
        guard found.count == width else { return nil }
        let value = found.reduce(0) { $0 * 10 + $1 }
        return range.contains(value) ? value : nil
    }

    private static func isWithinCodecRange(year: [Int], negative: Bool) -> Bool {
        let significant = year.drop { $0 == 0 }
        guard significant.count <= 4 else { return false }
        let magnitude = significant.reduce(0) { $0 * 10 + $1 }
        return (1...9999).contains(negative ? -magnitude : magnitude)
    }
}
