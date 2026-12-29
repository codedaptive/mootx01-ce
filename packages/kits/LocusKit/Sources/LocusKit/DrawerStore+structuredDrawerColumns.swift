// DrawerStore+structuredDrawerColumns.swift
//
// `structuredDrawerColumns`: the no-blob `drawers` projection.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    /// Every `drawers` column EXCEPT `content` — the no-blob structured
    /// projection. A `.structured`/`.bitmapOnly` load selects exactly these
    /// columns, so the content blob is never read out of storage. The set is
    /// the column list `drawerValues(_:)` writes minus `"content"`; a column
    /// added to the schema must be added here too or it reads as absent at
    /// `.structured`. `drawerFromRow` decodes an absent `content` to "" via
    /// `string(_:)`, so a structured drawer carries an empty body by design.
    /// `ssc_facts` and the subject trio are short derived text that exists
    /// precisely so a candidate row can be judged and rendered without
    /// hydrating content, so both ride the projection.
    static let structuredDrawerColumns: [String] = [
        "id", "parent_node_id", "sourceFile", "chunkIndex", "addedBy",
        "filedAt", "eventTime", "embeddingModelID", "tombstonedAt",
        "removedByBatch", "provenance", "adjectiveBitmap", "operationalBitmap",
        "lineageID", "udcCode", "udcFacets", "wikidataQID",
        "wikidataQidsSecondary",
        "ssc_facts",
        "subject", "subject_pipeline_version", "subject_at",
    ]
}
