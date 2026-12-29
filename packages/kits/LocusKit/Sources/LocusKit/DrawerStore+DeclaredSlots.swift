// DrawerStore+DeclaredSlots.swift
//
// The re-grade stamp margin and the declared slots of a column.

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
    /// Stamps reserved beyond the counted facts for a possible re-grade:
    /// room for facts filed between the count and the write transaction.
    /// A cascade that needs more refuses and its transaction rolls back.
    static let regradeStampMargin = 8

    /// The declared FieldSlots for a column: adjective ⇒ substrate basis;
    /// operational/provenance ⇒ LocusKit's frozen union slots.
    static func declaredSlots(for column: FieldSlot.Column) -> [FieldSlot] {
        // Source from the authoritative LocusKit-owned definitions, not from
        // the frozen Vocabulary object, which does not expose its union.
        switch column {
        case .adjective:
            return Array(Vocabulary.basis).filter { $0.column == .adjective }
        case .operational, .provenance:
            return Array(LocusKitVocabulary.unionSlots).filter { $0.column == column }
        }
    }
}
