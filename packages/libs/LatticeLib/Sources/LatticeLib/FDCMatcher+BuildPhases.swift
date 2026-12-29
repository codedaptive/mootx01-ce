// FDCMatcher+BuildPhases.swift
//
// Build phases M1..M5 of `FDCMatcher.init` (FDCMatcher.swift).

import Foundation

extension FDCMatcher {
    // MARK: - Build phases
    //
    // `internal` so FDCBuildBenchTests can time each phase on the real
    // inputs. None of them reads or writes instance state.

    /// M1 — intern. Collects every unique term across `signatures` (the recall
    /// sets), sorts them, and assigns ids 0..<n in that order. Source-signature
    /// terms are not interned: a source term that no signature carries has no
    /// id, and M6 drops it. This matches Rust `intern_terms`.
    /// Ascending String order → Int order == String order, so a `.sorted()` over
    /// term ids visits terms in the same sequence as a `.sorted()` over the
    /// original strings. That holds for NFC terms only: Swift String order equals
    /// Rust's byte order only for NFC input, and nothing normalises terms at build.
    /// NFC is an input requirement (docs/reference/LATTICELIB_SPEC.md § 5, Step 4).
    static func internTerms(signatures: [String: Set<String>]) -> [String: Int] {
        var allTerms = Set<String>()
        for (_, terms) in signatures { allTerms.formUnion(terms) }
        let sortedTerms = allTerms.sorted()
        var termToID: [String: Int] = Dictionary(minimumCapacity: sortedTerms.count)
        for (id, term) in sortedTerms.enumerated() { termToID[term] = id }
        return termToID
    }

    /// M2 — signature term ids. Maps each code's term set to a `Set<Int>` of
    /// interned ids. M1 interns the union of `signatures` terms, so
    /// `compactMap` drops nothing for these inputs.
    static func signatureTermIDs(
        _ signatures: [String: Set<String>],
        termToID: [String: Int]
    ) -> [String: Set<Int>] {
        var sigTermIDs: [String: Set<Int>] = Dictionary(minimumCapacity: signatures.count)
        for (code, terms) in signatures {
            sigTermIDs[code] = Set(terms.compactMap { termToID[$0] })
        }
        return sigTermIDs
    }

    /// M3 — inverted index. `codes` lists every signature code in ascending
    /// String order. `postings[id]` lists the positions in `codes` of the codes
    /// whose signature contains TermID `id`. Codes are visited in that order,
    /// so each postings list is ascending and needs no sort. `indexByID` is the
    /// same index keyed by TermID, holding the code strings. It has entries only
    /// for ids that some signature contains.
    static func invertIndex(
        _ sigTermIDs: [String: Set<Int>],
        termCount: Int
    ) -> (codes: [String], postings: [[Int]], indexByID: [Int: [String]]) {
        let codes = sigTermIDs.keys.sorted()
        var postings = [[Int]](repeating: [], count: termCount)
        for (position, code) in codes.enumerated() {
            for id in sigTermIDs[code] ?? [] { postings[id].append(position) }
        }
        var indexByID: [Int: [String]] = Dictionary(minimumCapacity: termCount)
        for id in 0..<termCount where !postings[id].isEmpty {
            indexByID[id] = postings[id].map { codes[$0] }
        }
        return (codes, postings, indexByID)
    }

    /// M4 — idf over the code signatures. df(t) = number of signatures
    /// containing t; N = number of signatures; idf(t) = ln(N / df(t)). A term
    /// in every signature carries idf 0. `dense` is indexed by TermID and is 0
    /// for ids no signature contains. `byID` holds an entry for each id that
    /// some signature contains.
    static func idfTable(
        _ sigTermIDs: [String: Set<Int>],
        termCount: Int
    ) -> (dense: [Double], byID: [Int: Double]) {
        var df = [Int](repeating: 0, count: termCount)
        for ids in sigTermIDs.values { for id in ids { df[id] += 1 } }
        let n = Double(sigTermIDs.count)
        var dense = [Double](repeating: 0, count: termCount)
        var byID: [Int: Double] = Dictionary(minimumCapacity: termCount)
        for id in 0..<termCount where df[id] > 0 {
            let idf = Foundation.log(n / Double(df[id]))
            dense[id] = idf
            byID[id] = idf
        }
        return (dense, byID)
    }

    /// M5 — per-signature norms (the big-signature penalty). `sigNorm` is
    /// sqrt(|sig|) for `.cosine`. `sigIDFNorm` is the IDF-weighted L2 norm for
    /// `.idfCosine`. Its sum of idf² is accumulated over TermIDs in ascending
    /// order, because floating-point addition is not associative and that order
    /// fixes the bits. The walk visits `postings` in TermID order, so each code
    /// adds its terms in that same order. A zero norm is stored as 0 and read at
    /// score time as "no division".
    static func norms(
        _ signatures: [String: Set<String>],
        codes: [String],
        postings: [[Int]],
        idfDense: [Double]
    ) -> (sigNorm: [String: Double], sigIDFNorm: [String: Double]) {
        var sumSquares = [Double](repeating: 0, count: codes.count)
        for id in postings.indices {
            let w = idfDense[id]
            for position in postings[id] { sumSquares[position] += w * w }
        }
        var normMap: [String: Double] = Dictionary(minimumCapacity: signatures.count)
        for (code, terms) in signatures {
            normMap[code] = terms.count > 0 ? Foundation.sqrt(Double(terms.count)) : 0
        }
        var idfNormMap: [String: Double] = Dictionary(minimumCapacity: codes.count)
        for (position, code) in codes.enumerated() {
            let ss = sumSquares[position]
            idfNormMap[code] = ss > 0 ? Foundation.sqrt(ss) : 0
        }
        return (normMap, idfNormMap)
    }
}
