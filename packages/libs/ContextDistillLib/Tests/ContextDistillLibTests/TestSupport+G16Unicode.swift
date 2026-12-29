// G-16 regex-class, casefold and ignore-case checks. The casefold and ignore-case checks
// call pyCasefold (pyCasefold.swift) and pyIgnoreCaseEqual (pyIgnoreCaseEqual.swift).

import Foundation
import Testing
@testable import ContextDistillLib

// MARK: - Frozen Python regex classes

/// Checks positives and negatives over every code point, retaining bounded diagnostics.
func g16RegexClass(_ section: String, predicate: (Unicode.Scalar) -> Bool) throws {
    let row = try #require(try g16Cases(section).first)
    let input = try #require(row["input"] as? [String: Int])
    let expected = try #require(row["expected"] as? [String: Any])
    let ranges = try #require(expected["ranges"] as? [[Int]])
    #expect(expected["unicode"] as? String == "17.0.0")
    #expect(input["start"] == 0 && input["end"] == 0x110000)
    var rangeIndex = 0
    var mismatches = 0
    var positives = 0
    var negatives = 0
    var examples: [String] = []
    for cp in 0..<0x110000 {
        while rangeIndex < ranges.count && ranges[rangeIndex][1] < cp {
            rangeIndex += 1
        }
        let want = rangeIndex < ranges.count && ranges[rangeIndex][0] <= cp
        guard let scalar = Unicode.Scalar(cp) else {
            // Surrogates cannot be helper inputs and must not be accepted by Python.
            #expect(!want)
            continue
        }
        if want { positives += 1 } else { negatives += 1 }
        let got = predicate(scalar)
        if got != want {
            mismatches += 1
            if examples.count < 20 {
                examples.append("U+\(String(cp, radix: 16, uppercase: true)): got \(got), want \(want)")
            }
        }
    }
    #expect(positives == expected["count"] as? Int)
    #expect(positives + negatives == 0x110000 - 0x800)
    #expect(mismatches == 0, "G-16 \(section): \(mismatches) differing code points; \(examples.joined(separator: "; "))")
}

/// The scalar for a code point, or nil when the value is not a Unicode scalar.
func g16Scalar(_ cp: Int) -> Unicode.Scalar? {
    UInt32(exactly: cp).flatMap { Unicode.Scalar($0) }
}

/// Runs pyCasefold and pyLower on each scalar, and on the whole input, and
/// compares the per-scalar mappings and the whole-input results with the vector.
func checkCasefoldTable() throws {
    let section = "casefold_table"
    for c in try g16Cases(section) {
        let name = g16Name(c)
        guard let input = c["input"] as? String, let expected = c["expected"] else {
            g16Malformed(section, name)
            continue
        }
        let scalars = Array(input.unicodeScalars)
        let mappings = scalars.map { s -> [String: Any] in
            [
                "cp": Int(s.value),
                "lower": g16String(pyLower([s])),
                "casefold": g16String(pyCasefold([s])),
            ]
        }
        let actual: [String: Any] = [
            "mappings": mappings,
            "lower": g16String(pyLower(scalars)),
            "casefold": g16String(pyCasefold(scalars)),
        ]
        g16Check(section, name, actual: actual, expected: expected)
    }
}

/// Checks pyIgnoreCaseEqual on each listed pair in both directions. For the
/// small probe alphabets it also checks that no unlisted pair whose lower()
/// values differ compares equal.
func checkIgnoreCasePairs() throws {
    let section = "ignorecase_pairs"
    for c in try g16Cases(section) {
        let name = g16Name(c)
        guard let input = c["input"] as? String,
              let expected = c["expected"] as? [String: Any],
              let listedPairs = expected["pairs"] as? [[String: Any]] else {
            g16Malformed(section, name)
            continue
        }
        var listed = Set<[UInt32]>()
        for pair in listedPairs {
            guard let lcp = pair["left_cp"] as? Int, let rcp = pair["right_cp"] as? Int,
                  let left = g16Scalar(lcp), let right = g16Scalar(rcp) else {
                g16Malformed(section, name)
                continue
            }
            #expect(pyIgnoreCaseEqual(left, right) && pyIgnoreCaseEqual(right, left),
                    "G-16 \(section) case \(name): listed pair \(lcp),\(rcp) is not equal both ways")
            listed.insert([left.value, right.value])
            listed.insert([right.value, left.value])
        }

        // The generator names the exhaustive all-pairs case with the prefix "all_".
        // Its alphabet is too large for an O(n²) negative check, so only the
        // listed pairs are checked for that case.
        guard !name.hasPrefix("all_") else { continue }

        var seen = Set<UInt32>()
        var alphabet: [Unicode.Scalar] = []
        for s in input.unicodeScalars where seen.insert(s.value).inserted {
            alphabet.append(s)
        }
        for i in alphabet.indices {
            for j in alphabet.indices where j > i {
                let a = alphabet[i]
                let b = alphabet[j]
                // Pairs with equal lower() values are outside the listing rule.
                guard pyLower([a]) != pyLower([b]) else { continue }
                guard !listed.contains([a.value, b.value]) else { continue }
                #expect(!pyIgnoreCaseEqual(a, b) && !pyIgnoreCaseEqual(b, a),
                        "G-16 \(section) case \(name): unlisted pair \(a.value),\(b.value) compares equal")
            }
        }
    }
}
