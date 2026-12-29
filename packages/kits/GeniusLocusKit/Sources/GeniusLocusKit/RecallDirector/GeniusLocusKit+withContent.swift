import CorpusKit
import CorpusKitWholeRecordDense
import EngramLib
import Foundation
import MootProductIdentity
import OSLog
import LocusKit
import SubstrateML
import SynapseKit

public extension GeniusLocusKit {
    // MARK: - Late-hydration helper

    /// Return a copy of `d` with its body re-materialized — the dense-first
    /// late-hydration step. The pool is loaded body-free (`content == ""`;
    /// the text column is projected away at `.structured`); this
    /// re-materializes the body onto the returned drawer for exactly the
    /// survivor/top-k ids, so the hydration selector can derive every
    /// rendering from `drawer.content` off returned hits. When `body` is
    /// empty this is an identity rebuild, so callers may invoke it
    /// unconditionally.
    internal func withContent(_ d: LocusKit.Drawer, _ body: String) -> LocusKit.Drawer {
        LocusKit.Drawer(
            id: d.id,
            content: body,
            parentNodeId: d.parentNodeId,
            sourceFile: d.sourceFile,
            chunkIndex: d.chunkIndex,
            addedBy: d.addedBy,
            filedAt: d.filedAt,
            eventTime: d.eventTime,
            embeddingModelID: d.embeddingModelID,
            tombstonedAt: d.tombstonedAt,
            removedByBatch: d.removedByBatch,
            provenance: d.provenance,
            adjectiveBitmap: d.adjectiveBitmap,
            operationalBitmap: d.operationalBitmap,
            lineageID: d.lineageID,
            udcCode: d.udcCode,
            udcFacets: d.udcFacets,
            wikidataQID: d.wikidataQID,
            wikidataQidsSecondary: d.wikidataQidsSecondary,
            // The SSC facts and the subject trio ride the structured pool
            // projection and must survive the rebuild — the candidate row
            // reads both off recall hits; dropping them here rendered every
            // hit as "(no subject)" regardless of storage.
            sscFacts: d.sscFacts,
            subject: d.subject,
            subjectPipelineVersion: d.subjectPipelineVersion,
            subjectAt: d.subjectAt
        )
    }
}
