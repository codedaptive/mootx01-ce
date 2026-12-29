// fakeHydrated.swift
//
// Rows hydrated at a LocusKit hydration level, as the in-memory backend does.

import Foundation
@testable import GeniusLocusKit
import LocusKit
@testable import NeuronKit
@testable import CognitionKit

/// The rows as LocusKit's `RecallStream` hydrates them on the in-memory
/// backend: `.bitmapOnly` empties `content` and keeps every other field
/// LocusKit keeps; `.structured` and `.full` pass the row through whole.
func fakeHydrated(_ rows: [Drawer], _ level: LocusKit.HydrationLevel) -> [Drawer] {
    guard level == .bitmapOnly else { return rows }
    return rows.map { d in
        Drawer(id: d.id, content: "", parentNodeId: d.parentNodeId,
               sourceFile: d.sourceFile, chunkIndex: d.chunkIndex,
               addedBy: d.addedBy, filedAt: d.filedAt, eventTime: d.eventTime,
               embeddingModelID: d.embeddingModelID, tombstonedAt: d.tombstonedAt,
               removedByBatch: d.removedByBatch, provenance: d.provenance,
               adjectiveBitmap: d.adjectiveBitmap, operationalBitmap: d.operationalBitmap,
               lineageID: d.lineageID, udcCode: d.udcCode, udcFacets: d.udcFacets,
               wikidataQID: d.wikidataQID, wikidataQidsSecondary: d.wikidataQidsSecondary)
    }
}
