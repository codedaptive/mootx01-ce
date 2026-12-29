import Foundation
import LocusKitSchemaMigrations

/// The resolver for an `upgradeLocusKitSchema` call on a store at LocusKit v20
/// or later. The routine consults its resolver only in the identity backfill of
/// a store at v10, and every caller of this type has refused, or never holds, a
/// store that old, so a call here is a caller's error and traps rather than
/// inventing a lineage id.
package struct UnreachableForeignKeyResolver: KGFactForeignKeyResolver {
    package init() {}

    package func lineageID(forStableSourceKey key: String) -> UUID {
        preconditionFailure("LocusKit identity backfill reached on a store at v20 or later")
    }
}
