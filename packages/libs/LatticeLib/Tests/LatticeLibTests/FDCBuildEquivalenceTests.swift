// FDCBuildEquivalenceTests.swift — the FDCMatcher build must produce exactly the
// tables the reference algorithm produces.
//
// `ReferenceFDCBuild` is a TEST-ONLY, single-function statement of the build
// algorithm. It is the oracle. Production (`FDCMatcher.init`, composed from the
// M1..M6 phase functions) must match it field by field, with Double values
// compared by bit pattern. Nothing here is compiled into the library.

import Foundation
import Testing
@testable import LatticeLib

/// Test-only oracle: the build algorithm as one straight-line function, using
/// the hashed and sort-based steps that define each table. Production
/// (`FDCMatcher.init`) reaches the same tables by a faster route (dense arrays,
/// postings built in code order), and this test checks that the two agree. It
/// takes no `frame` argument because no table depends on the frame.
enum ReferenceFDCBuild {

    struct Source {
        let label: [Int]
        let alias: [Int]
        let title: [Int]
        let article: [Int]

        var all: Set<Int> { Set(label).union(alias).union(title).union(article) }
    }

    struct Internals {
        let termToID: [String: Int]
        let sigTermIDs: [String: Set<Int>]
        let indexByID: [Int: [String]]
        let idfByID: [Int: Double]
        let sigNorm: [String: Double]
        let sigIDFNorm: [String: Double]
        let sourceTermIDs: [String: Source]
        let ownIDFByID: [Int: Double]
    }

    static func build(
        signatures: [String: Set<String>],
        sourceSignatures: [String: FDCSignatureSources]
    ) -> Internals {
        // 1. Collect every unique term across the signatures, sort alphabetically,
        //    and assign a dense integer id. Source-only terms get no id, as in Rust
        //    `intern_terms`. Ascending String order → Int order == String order for
        //    NFC terms (the input requirement in the SPEC), so any `.sorted()` on a
        //    Set<Int> of term ids visits terms in the same sequence as `.sorted()` on
        //    the original Set<String>.
        var allTerms = Set<String>()
        for (_, terms) in signatures { allTerms.formUnion(terms) }
        let sortedTerms = allTerms.sorted()
        var termToID: [String: Int] = Dictionary(minimumCapacity: sortedTerms.count)
        for (id, term) in sortedTerms.enumerated() { termToID[term] = id }

        var sigTermIDs: [String: Set<Int>] = Dictionary(minimumCapacity: signatures.count)
        for (code, terms) in signatures {
            sigTermIDs[code] = Set(terms.compactMap { termToID[$0] })
        }

        var idxByID: [Int: [String]] = [:]
        for (code, termIDs) in sigTermIDs {
            for id in termIDs { idxByID[id, default: []].append(code) }
        }
        for id in idxByID.keys { idxByID[id]!.sort() }

        var df: [String: Int] = [:]
        for (_, terms) in signatures { for t in terms { df[t, default: 0] += 1 } }
        let n = Double(signatures.count)
        var idfByID: [Int: Double] = Dictionary(minimumCapacity: df.count)
        for (t, d) in df {
            if let id = termToID[t] {
                idfByID[id] = d > 0 ? Foundation.log(n / Double(d)) : 0
            }
        }

        var normMap: [String: Double] = Dictionary(minimumCapacity: signatures.count)
        var idfNormMap: [String: Double] = Dictionary(minimumCapacity: signatures.count)
        for (code, terms) in signatures {
            normMap[code] = terms.count > 0 ? Foundation.sqrt(Double(terms.count)) : 0
            var ss = 0.0
            let sortedIDs = (sigTermIDs[code] ?? []).sorted()
            for id in sortedIDs { let w = idfByID[id] ?? 0; ss += w * w }
            idfNormMap[code] = ss > 0 ? Foundation.sqrt(ss) : 0
        }

        var sourceIDs: [String: Source] = [:]
        for (code, sources) in sourceSignatures {
            sourceIDs[code] = Source(
                label: sources.label.compactMap { termToID[$0] }.sorted(),
                alias: sources.alias.compactMap { termToID[$0] }.sorted(),
                title: sources.title.compactMap { termToID[$0] }.sorted(),
                article: sources.article.compactMap { termToID[$0] }.sorted())
        }

        var ownDF: [Int: Int] = [:]
        for sources in sourceIDs.values {
            for id in sources.all { ownDF[id, default: 0] += 1 }
        }
        let ownN = Double(max(sourceIDs.count, 1))
        var ownIDF: [Int: Double] = Dictionary(minimumCapacity: ownDF.count)
        for (id, count) in ownDF {
            ownIDF[id] = count > 0 ? Foundation.log(ownN / Double(count)) : 0
        }

        return Internals(
            termToID: termToID, sigTermIDs: sigTermIDs, indexByID: idxByID,
            idfByID: idfByID, sigNorm: normMap, sigIDFNorm: idfNormMap,
            sourceTermIDs: sourceIDs, ownIDFByID: ownIDF)
    }
}

@Suite("FDC build equivalence (production vs. reference)")
struct FDCBuildEquivalenceTests {

    /// Names of the tables that differ between production and the reference.
    /// Empty means every table matches.
    private func differingTables(
        _ production: FDCMatcher,
        _ reference: ReferenceFDCBuild.Internals
    ) -> [String] {
        var differing: [String] = []
        if production.termToID != reference.termToID { differing.append("termToID") }
        if production.sigTermIDs != reference.sigTermIDs { differing.append("sigTermIDs") }
        if production.indexByID != reference.indexByID { differing.append("indexByID") }
        if !bitIdentical(production.idfByID, reference.idfByID) { differing.append("idfByID") }
        if !bitIdentical(production.sigNorm, reference.sigNorm) { differing.append("sigNorm") }
        if !bitIdentical(production.sigIDFNorm, reference.sigIDFNorm) {
            differing.append("sigIDFNorm")
        }
        if !sourcesEqual(production.sourceTermIDs, reference.sourceTermIDs) {
            differing.append("sourceTermIDs")
        }
        if !bitIdentical(production.ownIDFByID, reference.ownIDFByID) {
            differing.append("ownIDFByID")
        }
        return differing
    }

    /// Key sets equal and every Double equal by bit pattern (not `==`, so
    /// -0.0 and 0.0, or two NaN payloads, are not silently merged).
    private func bitIdentical<K: Hashable>(_ a: [K: Double], _ b: [K: Double]) -> Bool {
        guard a.count == b.count else { return false }
        for (key, value) in a {
            guard let other = b[key], value.bitPattern == other.bitPattern else { return false }
        }
        return true
    }

    private func sourcesEqual(
        _ production: [String: FDCMatcher.SourceTermIDs],
        _ reference: [String: ReferenceFDCBuild.Source]
    ) -> Bool {
        guard production.count == reference.count else { return false }
        for (code, p) in production {
            guard let r = reference[code],
                  p.label == r.label, p.alias == r.alias,
                  p.title == r.title, p.article == r.article else { return false }
        }
        return true
    }

    @Test("real bundle: production build matches the reference over the same flatten")
    func realBundleMatchesReference() throws {
        // slow: end-to-end product validation (FDC build)
        // A reduced fixture would not prove that every real-bundle table agrees.
        // The same decode and flatten the runtime uses (FDC.makeBundle). The
        // semantic ranker is not decoded: it does not feed any table compared here.
        let lexicon = try #require(FDC.decodeLexicon())
        let frame = try #require(FDC.decodeFrame())
        let sigs = try #require(FDC.decodeSignatures())
        let flat = FDC.flattenSignatures(sigs)

        let production = FDCMatcher(
            lexicon: lexicon, frame: frame, signatures: flat.terms,
            sourceSignatures: flat.sources, stopThreshold: FDC.stopThreshold,
            scoreMode: .idf, useHierarchicalResolution: true)
        let reference = ReferenceFDCBuild.build(
            signatures: flat.terms, sourceSignatures: flat.sources)

        let differing = differingTables(production, reference)
        #expect(differing.isEmpty, "tables differ from reference: \(differing.joined(separator: ", "))")
        #expect(production.termToID.count == reference.termToID.count)
    }

    @Test("synthetic direct init: source-only terms are dropped, as in Rust")
    func syntheticSourceOnlyTermsAreDropped() throws {
        let lexicon = CanonicalizationLexicon(version: "t", language: "en", entries: [:])
        let frame = FDCFrame(frameVersion: "t", codes: [
            FDCEntry(code: "100", label: "a"),
            FDCEntry(code: "100.1", label: "b"),
            FDCEntry(code: "200", label: "c"),
        ])
        let signatures: [String: Set<String>] = [
            "100":   ["Q1", "Q2", "Q5"],
            "100.1": ["Q1", "Q5"],
            "200":   ["Q3"],
        ]
        // Q6, Q7, Q8 and Q9 appear only in sourceSignatures. They are not in
        // `signatures`, so M1 gives them no term id. M6 then drops them from
        // sourceTermIDs and from own df, as Rust build_source_term_ids does.
        // "300" has a source entry and no signature entry, so it keeps an entry
        // in sourceTermIDs whose four lists are all empty.
        let sourceSignatures: [String: FDCSignatureSources] = [
            "100":   FDCSignatureSources(label: ["Q1"], alias: ["Q9"], title: [], article: ["Q1", "Q8"]),
            "100.1": FDCSignatureSources(label: ["Q1", "Q5"], alias: [], title: ["Q7"], article: []),
            "300":   FDCSignatureSources(label: [], alias: ["Q9"], title: [], article: ["Q6"]),
        ]

        let production = FDCMatcher(
            lexicon: lexicon, frame: frame, signatures: signatures,
            sourceSignatures: sourceSignatures, stopThreshold: 1)
        let reference = ReferenceFDCBuild.build(
            signatures: signatures, sourceSignatures: sourceSignatures)

        let differing = differingTables(production, reference)
        #expect(differing.isEmpty, "tables differ from reference: \(differing.joined(separator: ", "))")

        // Source-only terms have no id, so they appear in no table.
        for term in ["Q6", "Q7", "Q8", "Q9"] {
            #expect(production.termToID[term] == nil, "source-only term \(term) must have no id")
        }
        #expect(production.sigTermIDs["300"] == nil)
        #expect(production.sourceTermIDs["300"] != nil)
        let source300 = try #require(production.sourceTermIDs["300"])
        #expect(source300.label.isEmpty)
        #expect(source300.alias.isEmpty)
        #expect(source300.title.isEmpty)
        #expect(source300.article.isEmpty)

        // "Q1" sits in two of code "100"'s source sets (label and article) and in
        // "100.1"'s label. Own df counts codes, so it is 2 over the 3 source entries,
        // giving own idf ln(3/2). A per-occurrence count would give df 3 and idf 0.
        let q1 = try #require(production.termToID["Q1"])
        #expect(production.ownIDFByID[q1] == Foundation.log(3.0 / 2.0))
    }
}
