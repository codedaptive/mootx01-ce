@testable import EstateEncryption

private typealias Migrator = EstateEncryptionMigrator

/// The counts that a fixture built with `rows` must report.
public func counts(_ rows: [Int]) -> EstateEncryptionMigrator.VerificationCounts {
    Migrator.VerificationCounts(
        drawers: rows[0], kgFacts: rows[1], tunnels: rows[2], recallTraces: rows[3])
}
