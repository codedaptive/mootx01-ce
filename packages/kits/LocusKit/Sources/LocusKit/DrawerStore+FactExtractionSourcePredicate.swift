import PersistenceKit
import SubstrateTypes

extension DrawerStore {
    /// SQL counterpart of Drawer.isFactExtractionSource. Selection
    /// (`factExtractionDebtBatch`), publication (`publishExtractedFacts`) and
    /// settlement (`markFactExtractionSettled`, `markFactExtractionRejected`)
    /// all filter on it, so a superseded source cannot get stuck. The column is
    /// generated as `adjectiveBitmap & 0x3F` (LocusKitSchema), the same field
    /// the Swift property reads with `& 63`. The membership names the same raws
    /// as the property (`DeclaredStateRaws.factExtractionSource`).
    static var factExtractionSourcePredicate: StoragePredicate {
        .and([
            .isNull(Column(table: "drawers", name: "tombstonedAt")),
            DeclaredStateRaws.membership(Column(table: "drawers", name: "g_state_cluster"),
                                         DeclaredStateRaws.factExtractionSource),
        ])
    }
}
