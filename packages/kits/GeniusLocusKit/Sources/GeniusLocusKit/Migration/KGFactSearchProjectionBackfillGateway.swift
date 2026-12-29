// KGFactSearchProjectionBackfillGateway.swift
//
// Thin gateway that injects FactExtractionKit's FactSearchProjection into
// LocusKit's KGFactSearchProjectionBackfill. LocusKit sits below
// FactExtractionKit and must not import it, so GeniusLocusKit, which depends
// on both, is the injection site.
//
// Run only by `mootx01 upgrade`, the sole migration vehicle.

import FactExtractionKit
import Foundation
import LocusKit
import PersistenceKit

/// Gateway that runs the search-projection backfill with FactExtractionKit's
/// concrete build function and version injected.
public enum KGFactSearchProjectionBackfillGateway {

    /// Run the search-projection backfill against `storage`, with the
    /// FactExtractionKit projection builder and version injected.
    ///
    /// - Parameters:
    ///   - storage: The estate's storage backend, already keyed.
    ///   - now: The instant the backfill's store open runs at: it stamps a
    ///     fresh estate's manifest.
    /// - Returns: Scanned and updated counts for the upgrade transcript.
    public static func run(
        storage: any Storage,
        now: Date
    ) async throws -> KGFactSearchProjectionBackfillReport {
        try await KGFactSearchProjectionBackfill.run(
            storage: storage,
            // Injected here: LocusKit sits below FactExtractionKit and must not depend on it.
            buildProjection: { subject, predicate, object in
                FactSearchProjection.build(
                    subject: subject,
                    predicate: predicate,
                    object: object,
                    aliases: []
                )
            },
            projectionVersion: FactSearchProjection.version,
            now: now
        )
    }
}
