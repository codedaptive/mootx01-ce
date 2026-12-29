import EstateEncryption

/// The refusal for a destination where anything already sits.
public func destinationExistsRefusal() -> EstateEncryptionMigrator.MigrationError {
    .sqlite(step: "attach", detail: "the destination already exists")
}
