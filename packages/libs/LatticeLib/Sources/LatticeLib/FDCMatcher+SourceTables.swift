// FDCMatcher+SourceTables.swift
//
// Build phase M6 of `FDCMatcher.init` (FDCMatcher.swift).

import Foundation

extension FDCMatcher {
    /// M6 — source-owned tables. Per code, the label, alias, title and article
    /// term ids, each sorted ascending. M1 interns signature terms only, so a
    /// source term with no id is dropped here: it appears in none of the four
    /// lists, adds no own idf, and gives no source or alias evidence (the alias
    /// check in `hasReviewedAliasEvidence` reads `termToID`). `ownIDFByID` is idf
    /// over code-owned evidence: df counts the codes whose own sources contain the
    /// term, and N is the number of codes with a source entry, floored at 1.
    static func sourceTables(
        _ sourceSignatures: [String: FDCSignatureSources],
        termToID: [String: Int]
    ) -> (sourceTermIDs: [String: SourceTermIDs], ownIDFByID: [Int: Double]) {
        var sourceIDs: [String: SourceTermIDs] = Dictionary(minimumCapacity: sourceSignatures.count)
        for (code, sources) in sourceSignatures {
            sourceIDs[code] = SourceTermIDs(
                label: sources.label.compactMap { termToID[$0] }.sorted(),
                alias: sources.alias.compactMap { termToID[$0] }.sorted(),
                title: sources.title.compactMap { termToID[$0] }.sorted(),
                article: sources.article.compactMap { termToID[$0] }.sorted())
        }

        // ownDF[id] counts the codes whose own sources contain `id`. A term can
        // appear in more than one of a code's four lists, so `lastCounted` holds
        // the position of the last code that counted each id, and a code counts
        // each id once.
        let termCount = termToID.count
        var ownDF = [Int](repeating: 0, count: termCount)
        var lastCounted = [Int](repeating: -1, count: termCount)
        for (position, sources) in sourceIDs.values.enumerated() {
            for list in [sources.label, sources.alias, sources.title, sources.article] {
                for id in list where lastCounted[id] != position {
                    lastCounted[id] = position
                    ownDF[id] += 1
                }
            }
        }
        let ownN = Double(max(sourceIDs.count, 1))
        var ownIDF: [Int: Double] = [:]
        for id in 0..<termCount where ownDF[id] > 0 {
            ownIDF[id] = Foundation.log(ownN / Double(ownDF[id]))
        }
        return (sourceIDs, ownIDF)
    }
}
