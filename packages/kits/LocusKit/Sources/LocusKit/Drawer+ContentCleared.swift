import Foundation

extension Drawer {
    /// This row with `content` emptied and every other stored field kept as
    /// is. The `.bitmapOnly` result shape of a frame-aware by-id load whose
    /// content predicate forced a `.full` read: the body is present for
    /// evaluation and cleared from what the caller receives (spec B-6).
    var contentCleared: Drawer {
        Drawer(
            id: id, content: "", parentNodeId: parentNodeId, sourceFile: sourceFile,
            chunkIndex: chunkIndex, addedBy: addedBy, filedAt: filedAt, eventTime: eventTime,
            embeddingModelID: embeddingModelID, tombstonedAt: tombstonedAt,
            removedByBatch: removedByBatch, provenance: provenance,
            adjectiveBitmap: adjectiveBitmap, operationalBitmap: operationalBitmap,
            lineageID: lineageID, udcCode: udcCode, udcFacets: udcFacets,
            wikidataQID: wikidataQID, wikidataQidsSecondary: wikidataQidsSecondary,
            sscFacts: sscFacts, subject: subject,
            subjectPipelineVersion: subjectPipelineVersion, subjectAt: subjectAt)
    }
}
