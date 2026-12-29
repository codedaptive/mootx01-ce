import EstateEncryption

/// The refusal for a destination that names the source database.
public func sourceIsDestinationRefusal() -> EstateEncryptionMigrator.MigrationError {
    .sqlite(step: "attach", detail: "the destination is the source database")
}
