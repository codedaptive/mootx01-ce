import PersistenceKit
import SubstrateTypes

public extension Drawer {
    /// A source is a declared cluster-A raw or superseded (16), and not
    /// tombstoned. Supersession preserves extractable source evidence. Every other
    /// state is not an extraction source however useful its history, including an
    /// undeclared raw, which reads as `.rejected`.
    var isFactExtractionSource: Bool {
        let rawState = adjectiveBitmap & 63
        return tombstonedAt == nil
            && DeclaredStateRaws.contains(rawState, DeclaredStateRaws.factExtractionSource)
    }
}
