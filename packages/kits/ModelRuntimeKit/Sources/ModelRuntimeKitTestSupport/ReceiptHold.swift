public enum ReceiptHold {
    public static func duration(from text: String?) -> Duration? {
        guard let text else { return nil }
        let parts = text.utf8.split(separator: UInt8(ascii: "."), maxSplits: 1, omittingEmptySubsequences: false)
        let zero = UInt8(ascii: "0")
        let digits = zero...UInt8(ascii: "9")
        guard parts.allSatisfy({ !$0.isEmpty && $0.allSatisfy(digits.contains) }) else { return nil }

        let whole = parts[0].drop(while: { $0 == zero })
        guard whole.count <= 3 else { return nil }
        let seconds = whole.reduce(0) { $0 * 10 + Int($1 - zero) }
        guard seconds <= 600 else { return nil }

        var nanos = 0
        if parts.count == 2 {
            let fraction = parts[1]
            guard seconds < 600 || fraction.allSatisfy({ $0 == zero }) else { return nil }
            var place = 100_000_000
            for digit in fraction.prefix(9) {
                nanos += Int(digit - zero) * place
                place /= 10
            }
        }
        guard seconds != 0 || nanos != 0 else { return nil }
        return .seconds(seconds) + .nanoseconds(nanos)
    }
}
