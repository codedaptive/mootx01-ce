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
    // MARK: - Hydration helper

    /// Apply `hydrationLevel` stripping to a drawer, mirroring the behaviour
    /// `RecallStream` enforces on the locus page-emission path (see
    /// `RecallStream.AsyncIterator.hydrate`).
    ///
    /// `.bitmapOnly` rebuilds the `Drawer` with `content = ""` while preserving
    /// every other field (notably the bitmap columns — adjective, operational,
    /// provenance — which are the entire point of this tier).
    /// `.structured` and `.full` return the drawer unchanged.
    internal func applyHydration(
        _ d: LocusKit.Drawer,
        level: LocusKit.HydrationLevel
    ) -> LocusKit.Drawer {
        switch level {
        case .bitmapOnly:
            return LocusKit.Drawer(
                id: d.id,
                content: "",
                parentNodeId: d.parentNodeId,
                sourceFile: d.sourceFile,
                chunkIndex: d.chunkIndex,
                addedBy: d.addedBy,
                filedAt: d.filedAt,
                // Preserve eventTime (ING-01): bitmapOnly hydration
                // must not collapse the event clock onto filedAt.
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
                wikidataQidsSecondary: d.wikidataQidsSecondary
            )
        case .structured, .full:
            return d
        }
    }
}
