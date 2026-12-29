import Foundation

/// Typed key constants for the v1 manifest key-value table.
/// Raw value is the exact string stored in `manifest.key`.
/// Per GENIUSLOCUS_ARCHITECTURE_SPEC.md § 5.9.
public enum ManifestKey: String, Sendable, CaseIterable {

    // MARK: Required keys (18)
    case manifestVersion         = "manifest_version"
    case schemaVersion           = "schema_version"
    case estateUUID              = "estate_uuid"
    case estateName              = "estate_name"
    case ownerIdentifier         = "owner_identifier"
    case latticeCitation         = "lattice_citation"
    case frameworkProfile        = "framework_profile"
    case frameworkProfileDefinition = "framework_profile_definition"
    case zoomWindowLow           = "zoom_window_low"
    case zoomWindowHigh          = "zoom_window_high"
    case accessPosture           = "access_posture"
    case provenanceDefaults      = "provenance_defaults"
    case activeStorageMode       = "active_storage_mode"
    case tablesPresent           = "tables_present"
    case createdAt               = "created_at"
    case lastModified            = "last_modified"
    case bitmapLayoutVersion     = "bitmap_layout_version"
    case provenanceBitmapVersion = "provenance_bitmap_version"

    // MARK: Optional keys (7)
    case federationGroupID           = "federation_group_id"
    case miningPatternsHash          = "mining_patterns_hash"
    case tinyModelID                 = "tiny_model_id"
    case tinyModelTrainingCorpusSize = "tiny_model_training_corpus_size"
    case operationalBitmapLayouts    = "operational_bitmap_layouts"

    /// The estate's Ed25519 (Curve25519 signing) public key, base64 of
    /// the raw 32-byte representation. Generated on first open (see
    /// `Estate.open`) and used as the estate's federation identity for
    /// grant signing. Per the ConvergenceKit replication surface and
    /// data-movement privacy tiers. Safe to store here — public keys have no confidentiality
    /// requirement.
    case ed25519PublicKey            = "ed25519_public_key"

    /// Read-only seam for an estate whose manifest may still hold a plaintext
    /// private key.
    /// On Apple, the private signing key lives in the Keychain
    /// (kSecClassGenericPassword, kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly,
    /// account = estate UUID) and is loaded by `Estate.open` into memory for
    /// the lifetime of the Estate instance. The manifest MUST NOT carry raw
    /// private-key bytes: manifest.value is ordinary, unencrypted metadata
    /// readable by anyone with database or backup access.
    ///
    /// This key is never written by current code. The field is kept here so
    /// `DrawerStore.readManifest()` can decode it if it happens to be present
    /// in an old database — `ManifestValues.ed25519PrivateKeyWrapped` will
    /// carry the value but it is never used by any kit path for signing.
    case ed25519PrivateKeyWrapped    = "ed25519_private_key_wrapped"

    /// The 18 required keys that every conforming estate must populate.
    public static let required: [ManifestKey] = [
        .manifestVersion, .schemaVersion, .estateUUID, .estateName,
        .ownerIdentifier, .latticeCitation, .frameworkProfile,
        .frameworkProfileDefinition, .zoomWindowLow, .zoomWindowHigh,
        .accessPosture, .provenanceDefaults, .activeStorageMode,
        .tablesPresent, .createdAt, .lastModified,
        .bitmapLayoutVersion, .provenanceBitmapVersion
    ]

    /// The 7 optional keys. Absent means "not configured". A manifest row
    /// under the retired key `index_composition_policy` is not a key: it is
    /// left in place and ignored.
    public static let optional: [ManifestKey] = [
        .federationGroupID, .miningPatternsHash, .tinyModelID,
        .tinyModelTrainingCorpusSize, .operationalBitmapLayouts,
        .ed25519PublicKey, .ed25519PrivateKeyWrapped
    ]
}
