// KGFactStatusCounts.swift — LocusKit
//
// The kg-fact count an estate status reports, taken by SQL COUNT through the
// row store where it can, instead of by loading every fact (O(estate) per call).

import Foundation

/// The kg-fact counts of an estate status.
///
/// The count covers the facts `allKGFacts()` returns: RowState raw below the
/// Cluster-B floor (16) and passing derivation acceptance
/// (`filterAcceptedFactDerivations`). Facts with no derivation marker and no
/// binding are counted by COUNT alone; only bound or marked facts are read to
/// apply the acceptance check, which compares each one's source drawer.
public struct KGFactStatusCounts: Sendable, Equatable {
    /// Active facts that pass derivation acceptance, provisional or accepted.
    public let active: Int

    /// The count.
    public init(active: Int) {
        self.active = active
    }
}
