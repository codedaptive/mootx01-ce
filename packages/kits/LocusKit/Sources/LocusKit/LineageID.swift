import Foundation
import SubstrateTypes

/// Stable lineage identifier — UUID identifying a content lineage.
/// All versions of the same content share one LineageID per spec § 5.10.
public typealias LineageID = UUID
