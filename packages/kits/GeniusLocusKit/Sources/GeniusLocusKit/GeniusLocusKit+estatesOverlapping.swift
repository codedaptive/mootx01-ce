import Foundation
import LocusKit

/// Cross-estate read fan-out on `GeniusLocusKit`.
///
/// Lattice-scoped fan-out is the kit's only cross-estate
/// behavior. Given a `LatticeRegion`, the kit routes a `RecallFrame`
/// to every open estate whose zoom window overlaps the region, then
/// aggregates the per-estate results. Estates whose windows are
/// disjoint from the region return nothing for that query — they are
/// not consulted, so no work is done in them.
///
/// This is not federation. Federation is a ConvergenceKit and ARIA_MCP
/// concern (spec invariant I-13: the substrate does not federate).
/// Cross-estate read fan-out here only routes local reads across
/// locally-opened estates and does not cross the device boundary.
public extension GeniusLocusKit {

    // MARK: - estatesOverlapping

    /// The handles of all open estates whose zoom windows overlap
    /// `region`.
    ///
    /// Overlap is non-emptiness of the closed-interval intersection:
    /// `low <= h.zoomWindowHigh && high >= h.zoomWindowLow`. The
    /// implementation is a single pass over the registry; the kit is
    /// designed for tens of estates per device per spec § 4.10, so
    /// linear traversal is appropriate.
    ///
    /// - Throws: `.invalidLatticeRegion` if `region.low > region.high`.
    func estatesOverlapping(_ region: LatticeRegion) throws -> [EstateHandle] {
        guard region.low <= region.high else {
            throw GeniusLocusKitError.invalidLatticeRegion(
                low: region.low, high: region.high
            )
        }
        return registry.keys.filter { handle in
            handle.zoomWindowLow <= region.high &&
            handle.zoomWindowHigh >= region.low
        }
    }

}
