import Foundation
import LocusKit

/// Return testNow minus one hour plus one second per drawer already in the
/// estate, including tombstoned rows. Seeds then have distinct rising instants,
/// so the review engine's newest-first order does not depend on random drawer IDs.
public func nextSeedInstant(in estate: Estate) async throws -> Date {
    testNow.addingTimeInterval(-3600 + Double(try await estate.allDrawers().count))
}
