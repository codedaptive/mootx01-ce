// Transcript clock rewriting for the complete representation.

import Foundation

extension CompleteText {
    static func clocks(_ source: String, count: (String) -> Int) -> String {
        guard let marker = match(#"(?:\A|\n)## Transcript[ \t]*\r?(?=\n|\z)"#, source) else { return source }
        var output = ""; var edits = 0; var previous = "0"
        for line in lines(String(source[marker.end...])) {
            if strip(line).isEmpty { output += line; continue }
            guard let m = match(#"^\[(\d{2,}):(\d{2})(?::(\d{2}))?\] "#, line),
                  let a = decimal(m[1]), let bs = decimal(m[2]), let b = Int(bs), b < 60 else { return source }
            let c = m.groups[3].flatMap(decimal).flatMap(Int.init)
            if m.groups[3] != nil && c == nil { return source }
            if let c, c >= 60 { return source }
            let value = multiplyAdd(a, by: c == nil ? 60 : 3600, add: c == nil ? b : b * 60 + c!)
            guard value.count > previous.count || (value.count == previous.count && value >= previous) else { return source }
            previous = value; edits += 1
            output += "\(value) " + line[m.end...]
        }
        guard edits >= 8 else { return source }
        let candidate = source[..<marker.end] + "\nEach nonblank line starts with its elapsed time in seconds, followed by the spoken segment.\n" + output
        return count(candidate) < count(source) ? candidate : source
    }
    private static func decimal(_ text: String) -> String? {
        var output = ""
        for scalar in text.unicodeScalars {
            guard scalar.properties.generalCategory == .decimalNumber,
                  let value = scalar.properties.numericValue else { return nil }
            output += String(Int(value))
        }
        let stripped = output.drop(while: { $0 == "0" })
        return stripped.isEmpty ? "0" : String(stripped)
    }
    private static func multiplyAdd(_ number: String, by factor: Int, add: Int) -> String {
        var carry = add; var digits: [UInt8] = []
        for digit in number.utf8.reversed() {
            let value = Int(digit - 48) * factor + carry
            digits.append(UInt8(value % 10) + 48); carry = value / 10
        }
        while carry > 0 { digits.append(UInt8(carry % 10) + 48); carry /= 10 }
        return String(decoding: digits.reversed(), as: UTF8.self)
    }
}
