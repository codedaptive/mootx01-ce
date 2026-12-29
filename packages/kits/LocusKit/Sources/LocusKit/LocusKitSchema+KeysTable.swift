import Foundation
import SubstrateML
import PersistenceKit

extension LocusKitSchema {
    // MARK: - keys
    //
    // At-rest encryption key registry (federation disclosure controls,
    // Appendix A.1). Maps a stable key identifier to the wrapped key bytes.
    // `wrapped` is intended to hold the data key wrapped by the platform keystore
    // (Secure Enclave / TPM) — the registry must never hold a raw unwrapped key.
    // `created_at` is TEXT ISO8601 per the fleet date-storage rule.
    // drawers.keyID references key_id; a record under an absent key is
    // unreadable, not missing (Appendix A.1).
    //
    // Nothing writes this table: it is declared and stays empty. The per-row
    // content key is not kept here. In row-encryption mode an open store holds
    // it in its encryption configuration, `EstateEncryptionConfig.key` in both
    // ports (the row-encryption constructor, Swift
    // `EstateEncryptionConfig(.rowEncryption)` and Rust
    // `EstateEncryptionConfig::row_encryption()`, mints a fresh one), and
    // PersistenceKit's row seal (`encryptedForWrite` / `encrypted_for_write`)
    // reads it from there.
    // `wrapped` must hold a key wrapped by the platform keystore (Secure
    // Enclave / TPM), never a raw key: writing a raw key here would be a
    // security regression.
    static let keysTable = TableDeclaration(
        name: "keys",
        columns: [
            .text("key_id"),
            .text("algorithm"),     // e.g. "AES-GCM-256"
            .blob("wrapped"),       // key bytes wrapped by platform keystore
            .timestamp("created_at"),
            // Forward-compatibility slot: nullable `.json`. It reserves a slot, not a
            // shape, so future key-registry metadata (rotation lineage, KMS provider
            // tags) can be stored here without a migration. Writes leave it NULL, and
            // no reader consults it.
            .json("ext", nullable: true)
        ],
        primaryKey: ["key_id"]
    )
}
