import Foundation

extension SourceAttributionProof {
    /// The grounding tokens of `text`, as UTF-8 bytes, exactly as Rust
    /// `grounding_tokens` computes them (shared fixture
    /// `Tests/Conformance/grounding_tokens_v1.json`). A token is a maximal run
    /// of alphanumeric scalars, meaning Unicode Alphabetic or general category
    /// Nd, Nl or No, never private use (Rust `char::is_alphanumeric`; Foundation's
    /// `CharacterSet.alphanumerics` also holds combining marks, which would
    /// keep `é` spelled `e` + U+0301 as one token where Rust splits it). Each
    /// token is lowercased scalar by scalar with the full lowercase mapping,
    /// and a capital sigma ending a cased word becomes final sigma (Rust
    /// `str::to_lowercase`; `String.lowercased()` has no final-sigma rule).
    static func groundingTokens(_ text: String) -> Set<[UInt8]> {
        func alphanumeric(_ scalar: Unicode.Scalar) -> Bool {
            let properties = scalar.properties
            // Swift's tables mark 35 private-use scalars (U+F882 and others)
            // Alphabetic where Rust's do not: private use is
            // never alphanumeric here.
            guard properties.generalCategory != .privateUse else { return false }
            return properties.isAlphabetic
                || [.decimalNumber, .letterNumber, .otherNumber].contains(properties.generalCategory)
        }
        return Set(text.unicodeScalars.split(whereSeparator: { !alphanumeric($0) }).map { run in
            let scalars = Array(run)
            var lowered = ""
            for (index, scalar) in scalars.enumerated() {
                guard scalar == "\u{03A3}" else { lowered += scalar.properties.lowercaseMapping; continue }
                // Final_Sigma (Unicode § 3.13): a cased letter before it and
                // none after it, case-ignorable scalars skipped both ways.
                let before = scalars[..<index].reversed().first { !$0.properties.isCaseIgnorable }
                let after = scalars[(index + 1)...].first { !$0.properties.isCaseIgnorable }
                let final = before?.properties.isCased == true && after?.properties.isCased != true
                lowered += final ? "\u{03C2}" : "\u{03C3}"
            }
            return Array(lowered.utf8)
        })
    }
}
