import CorpusKit
import CorpusKitProviders
import Foundation
import LocusKit
import PersistenceKit
import SubstrateTypes

extension GeniusLocusKit {
    /// The wing's admitted drawers from the drawer rows alone, in id order,
    /// one past `maxDocuments` kept so an over-budget wing still reads as over
    /// budget: callers that need only the membership stop here.
    func wingLexiconEligible(_ handle: EstateHandle, wingID: String,
                                     maxDocuments: Int) async throws -> [Drawer] {
        let estate = try estate(for: handle)
        // One node read for the wing, never the whole wing list per call:
        // the census calls this once per wing, and listing every wing each
        // time would make the census quadratic in the wing count.
        guard corpusKits[handle] != nil, let wingUUID = UUID(uuidString: wingID),
              let wing = try await estate.nodeStore.getNode(id: wingUUID),
              wing.depth == 1, !wing.isTombstoned
        else { throw WingLexiconError.invalidWingID }
        // The wing's own drawers in one indexed query (its rooms and chests),
        // never a page walk of the whole estate per wing, which would read every
        // drawer once per wing. Sorted by id so the membership revision is
        // deterministic; one document past the budget is kept so an over-budget
        // wing still reads as `budgetExceeded` to the census.
        let drawers = try await estate.drawersIn(wing: wing.displayName).sorted { $0.id < $1.id }
        return Array(drawers.filter(Self.wingLexiconAdmits).prefix(maxDocuments + 1))
    }

    /// Whether a drawer is admitted to a wing lexicon cohort: a live drawer
    /// in state 3 or below at sensitivity 0 or 16.
    static func wingLexiconAdmits(_ drawer: Drawer) -> Bool {
        let state = Int64(drawer.adjectiveBitmap & 0x3f)
        let sensitivity = Int64((drawer.adjectiveBitmap >> 6) & 0x3f)
        return state <= 3 && (sensitivity == 0 || sensitivity == 16) && drawer.tombstonedAt == nil
    }

    /// The wing's admitted membership (id, state, tier per admitted drawer,
    /// in id order): what a rebuild's still-current check compares, one
    /// indexed wing read and no second resolution of every source record. A
    /// drawer's content is immutable per id (`LocusDrawerCorpusContentSource`),
    /// so the same membership is the same cohort.
    nonisolated func wingLexiconMembership(_ eligible: [Drawer]) -> [String] {
        eligible.map { "\($0.id):\($0.adjectiveBitmap & 0xfff)" }
    }

    /// Resolve the eligible drawers' source text; a drawer with no source
    /// record is left out. An attached engine's records are built from the
    /// eligible rows already read, with no second drawer read; a standalone
    /// engine's come from one batched read of its source (`cohortRecords`).
    func wingLexiconDocuments(_ handle: EstateHandle, _ eligible: [Drawer]) async throws -> [WingLexiconDocument] {
        guard let corpus = corpusKits[handle] else { throw WingLexiconError.invalidWingID }
        let records = try await Self.cohortRecords(eligible, corpus: corpus)
        var output: [WingLexiconDocument] = []
        for drawer in eligible {
            guard let record = records[drawer.id] else { continue }
            output.append(.init(id: record.id, revision: record.revision,
                digest: record.digest, text: record.effectiveDenseText,
                rawState: Int64(drawer.adjectiveBitmap & 0x3f),
                rawSensitivity: Int64((drawer.adjectiveBitmap >> 6) & 0x3f)))
        }
        return output
    }

    func wingLexiconCohort(_ handle: EstateHandle, wingID: String,
                                   maxDocuments: Int) async throws -> [WingLexiconDocument] {
        try await wingLexiconDocuments(handle, wingLexiconEligible(handle, wingID: wingID, maxDocuments: maxDocuments))
    }

    nonisolated func wingLexiconRevision(_ documents: [WingLexiconDocument], wingID: String) -> String {
        let identities = documents.map {
            "\($0.id):\($0.revision):\($0.digest):\($0.rawState):\($0.rawSensitivity)"
        }.joined(separator: "\n")
        return CorpusContentDigest.digest(Data("\(wingID.lowercased())\n\(identities)".utf8))
    }
}
