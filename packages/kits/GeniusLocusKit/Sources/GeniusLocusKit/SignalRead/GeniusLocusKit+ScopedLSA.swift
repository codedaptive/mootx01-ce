import CorpusKit
import CorpusKitProviders
import Foundation
import LocusKit
import PersistenceKit

extension GeniusLocusKit {
    func scopedLSAWings(_ handle: EstateHandle) async throws -> [(id: String, name: String)] {
        guard registry[handle] != nil, let storage = storages[handle] else { return [] }
        let rows = try await storage.rowStore.query(
            table: "nodes",
            where: .and([
                .eq(Column(table: "nodes", name: "depth"), .int(1)),
                .isNull(Column(table: "nodes", name: "tombstoned_hlc"))
            ]), orderBy: [], limit: nil, offset: nil)
        return rows.compactMap { row in
            let id: String
            switch row["id"] {
            case .uuid(let value)?: id = value.uuidString.lowercased()
            case .text(let value)?: id = value.lowercased()
            default: return nil
            }
            guard case let .text(name)? = row["display_name"] else { return nil }
            return (id, name)
        }.sorted { $0.id < $1.id }
    }

    /// The wing's LSA cohort is the admitted wing cohort the lexicon reads:
    /// one node read for the wing and one indexed `drawersIn(wing:)` query,
    /// never a page walk of every active drawer in the estate per wing. The
    /// eligibility rule (state 0-3, sensitivity Normal or Elevated, not
    /// tombstoned) and the id order feed the membership revision that every
    /// stored generation is checked against. Unknown sensitivity encodings
    /// fail closed. No copied text is stored.
    internal func scopedLSACohort(_ handle: EstateHandle, wingID: String,
                                 maxDocuments: Int) async throws -> [ScopedLSADocument] {
        let cohort: [WingLexiconDocument]
        do {
            cohort = try await wingLexiconCohort(handle, wingID: wingID.lowercased(), maxDocuments: maxDocuments)
        } catch WingLexiconError.invalidWingID {
            throw ScopedLSAError.invalidWingID
        }
        return scopedLSADocuments(cohort)
    }

    internal nonisolated func scopedLSADocuments(_ cohort: [WingLexiconDocument]) -> [ScopedLSADocument] {
        cohort.map { .init(id: $0.id, revision: $0.revision, digest: $0.digest, text: $0.text) }
    }

    /// Wing LSA is off: LSA moves to chests, and until that
    /// lands the import tail, the dreaming ALPHA trigger and moot_reindex do
    /// not build or maintain the wing basis. The kit functions stay callable
    /// (tests).
    ///
    /// KNOWN DEFECTS, to fix before this is turned back on or as part of the
    /// chest LSA rewrite that replaces it (measured on a 1,177,023-drawer estate):
    ///   1. The corpus basis retrain still trains a per-wing `lsa-v1/<wing>`
    ///      provider slot for every wing, so wing LSA work happens through the
    ///      retrain path even while this switch is off.
    ///   2. Publishing a shadow generation (`publishShadowGeneration` /
    ///      `publish_shadow_generation`) rebuilds the whole binary index from the
    ///      vectors table, once per published wing basis: 575 wings meant 575 full
    ///      rebuilds.
    ///   3. Building a wing basis reads every drawer of the wing; a reindex over all
    ///      wings reads the whole estate.
    public static let wingLSAEnabled = false

    /// The wing lexicons an import tail builds inline before it leaves the
    /// rest to the duty drain. Each build reads its whole wing and rewrites
    /// the wing's payload in one transaction, so an import that touches
    /// hundreds of wings (one wing per person) would spend minutes in the
    /// tail, ahead of the next part's writes. The wings past this bound are
    /// reported owed (`deferredToDrain`); their counts are already folded and
    /// dirty from the import's own writes, so the wing-lexicon duty census
    /// counts each one and `runWingLexiconBatch` builds it, one wing a batch.
    public static let importTailLexiconBuildLimit = 16
}
