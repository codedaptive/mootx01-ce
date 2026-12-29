import GeniusLocusKit

extension GLKMigrationCatalog {
    /// Whether the compiled hops carry every estate from `floor` to the
    /// current format: false for a nil floor, otherwise true when each known
    /// hop whose source format is at or above `floor` is in `compiledHops`.
    /// Hops are named by their source format; 1.1 through 1.3 have no hop.
    public static func chainReachesCurrent(
        floor: EstateFormatVersion?,
        compiledHops: Set<EstateFormatVersion>
    ) -> Bool {
        guard let floor else { return false }
        return knownHopSources.allSatisfy { $0 < floor || compiledHops.contains($0) }
    }

    private static let knownHopSources: [EstateFormatVersion] = [
        .v1_0, .v1_4, .v1_5, .v1_6, .v1_7, .v1_8, .v1_9, .v1_10, .v1_11,
        .v1_12, .v1_13, .v1_14, .v1_15, .v1_16, .v1_17, .v1_18,
    ]
}
