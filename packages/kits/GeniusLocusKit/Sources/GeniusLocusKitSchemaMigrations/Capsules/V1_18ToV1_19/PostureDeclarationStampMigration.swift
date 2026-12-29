#if GLK_MIGRATION_V1_18_TO_V1_19
import Foundation
import GeniusLocusKit
import PersistenceKit

/// Offline 1.18→1.19, the posture-declaration stamp hop: stamps 1.19 and writes
/// nothing else.
///
/// Why: format 1.19 marks that an estate declares its at-rest posture only by an
/// owner's choice. A stamp below 1.19 may carry a plaintext declaration made
/// without an owner's choice for a database file absent at declaration time.
/// The hop does not read, judge or rewrite any posture: it only moves the stamp,
/// so that an estate stamped 1.19 is one the owner's own declaration governs.
/// GeniusLocusKit reads no posture from the stamp.
///
/// A 1.18 stamp is stamped 1.19; a 1.19 stamp is a no-op and writes nothing.
/// Any other stamp, or no stamp, is refused before any write, so a 1.17 estate
/// never reaches this hop without the tombstone hop having run first (the chain
/// orders them).
public enum PostureDeclarationStampMigration {
    /// What one run did.
    public struct Report: Sendable, Equatable {
        /// True when this run wrote the 1.19 stamp; false when the estate already
        /// carried it.
        public let stamped: Bool

        /// Creates a report.
        public init(stamped: Bool) {
            self.stamped = stamped
        }
    }

    @discardableResult
    package static func run(storage: any Storage, now: Date) async throws -> Report {
        let format = EstateFormatStore(storage: storage)
        let found = try await format.readIfPresent()
        if found == .v1_19 { return Report(stamped: false) }
        guard found == .v1_18 else {
            throw PostureDeclarationStampMigrationError.unsupportedFormat(found)
        }
        try await format.stamp(.v1_19, now: now)
        return Report(stamped: true)
    }
}
#endif
