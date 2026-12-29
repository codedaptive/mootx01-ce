use super::ManifestKey;

impl ManifestKey {
    /// Stored string for this key: the value written into `manifest.key`.
    pub fn as_str(self) -> &'static str {
        match self {
            ManifestKey::ManifestVersion => "manifest_version",
            ManifestKey::SchemaVersion => "schema_version",
            ManifestKey::EstateUUID => "estate_uuid",
            ManifestKey::EstateName => "estate_name",
            ManifestKey::OwnerIdentifier => "owner_identifier",
            ManifestKey::LatticeCitation => "lattice_citation",
            ManifestKey::FrameworkProfile => "framework_profile",
            ManifestKey::FrameworkProfileDefinition => "framework_profile_definition",
            ManifestKey::ZoomWindowLow => "zoom_window_low",
            ManifestKey::ZoomWindowHigh => "zoom_window_high",
            ManifestKey::AccessPosture => "access_posture",
            ManifestKey::ProvenanceDefaults => "provenance_defaults",
            ManifestKey::ActiveStorageMode => "active_storage_mode",
            ManifestKey::TablesPresent => "tables_present",
            ManifestKey::CreatedAt => "created_at",
            ManifestKey::LastModified => "last_modified",
            ManifestKey::BitmapLayoutVersion => "bitmap_layout_version",
            ManifestKey::ProvenanceBitmapVersion => "provenance_bitmap_version",
            ManifestKey::FederationGroupID => "federation_group_id",
            ManifestKey::MiningPatternsHash => "mining_patterns_hash",
            ManifestKey::TinyModelID => "tiny_model_id",
            ManifestKey::TinyModelTrainingCorpusSize => "tiny_model_training_corpus_size",
            ManifestKey::OperationalBitmapLayouts => "operational_bitmap_layouts",
            ManifestKey::Ed25519PublicKey => "ed25519_public_key",
            ManifestKey::Ed25519PrivateKeyWrapped => "ed25519_private_key_wrapped",
        }
    }

    /// Decode a stored key string back to the typed case. Returns
    /// `None` for unrecognised strings; the caller decides how to
    /// surface forward-schema rows.
    ///
    /// Returns `Option<ManifestKey>` rather than `Result<_, _>`, so this
    /// does not implement `std::str::FromStr` (different return type).
    /// The name matches Swift's `init(rawValue:)`, so both ports spell this lookup the same way.
    /// The allow attribute on this fn suppresses the lint about the similar name.
    #[allow(clippy::should_implement_trait)]
    pub fn from_str(s: &str) -> Option<ManifestKey> {
        Some(match s {
            "manifest_version" => ManifestKey::ManifestVersion,
            "schema_version" => ManifestKey::SchemaVersion,
            "estate_uuid" => ManifestKey::EstateUUID,
            "estate_name" => ManifestKey::EstateName,
            "owner_identifier" => ManifestKey::OwnerIdentifier,
            "lattice_citation" => ManifestKey::LatticeCitation,
            "framework_profile" => ManifestKey::FrameworkProfile,
            "framework_profile_definition" => ManifestKey::FrameworkProfileDefinition,
            "zoom_window_low" => ManifestKey::ZoomWindowLow,
            "zoom_window_high" => ManifestKey::ZoomWindowHigh,
            "access_posture" => ManifestKey::AccessPosture,
            "provenance_defaults" => ManifestKey::ProvenanceDefaults,
            "active_storage_mode" => ManifestKey::ActiveStorageMode,
            "tables_present" => ManifestKey::TablesPresent,
            "created_at" => ManifestKey::CreatedAt,
            "last_modified" => ManifestKey::LastModified,
            "bitmap_layout_version" => ManifestKey::BitmapLayoutVersion,
            "provenance_bitmap_version" => ManifestKey::ProvenanceBitmapVersion,
            "federation_group_id" => ManifestKey::FederationGroupID,
            "mining_patterns_hash" => ManifestKey::MiningPatternsHash,
            "tiny_model_id" => ManifestKey::TinyModelID,
            "tiny_model_training_corpus_size" => ManifestKey::TinyModelTrainingCorpusSize,
            "operational_bitmap_layouts" => ManifestKey::OperationalBitmapLayouts,
            "ed25519_public_key" => ManifestKey::Ed25519PublicKey,
            "ed25519_private_key_wrapped" => ManifestKey::Ed25519PrivateKeyWrapped,
            _ => return None,
        })
    }

    /// The 18 required keys that every conforming estate must populate.
    pub const REQUIRED: [ManifestKey; 18] = [
        ManifestKey::ManifestVersion,
        ManifestKey::SchemaVersion,
        ManifestKey::EstateUUID,
        ManifestKey::EstateName,
        ManifestKey::OwnerIdentifier,
        ManifestKey::LatticeCitation,
        ManifestKey::FrameworkProfile,
        ManifestKey::FrameworkProfileDefinition,
        ManifestKey::ZoomWindowLow,
        ManifestKey::ZoomWindowHigh,
        ManifestKey::AccessPosture,
        ManifestKey::ProvenanceDefaults,
        ManifestKey::ActiveStorageMode,
        ManifestKey::TablesPresent,
        ManifestKey::CreatedAt,
        ManifestKey::LastModified,
        ManifestKey::BitmapLayoutVersion,
        ManifestKey::ProvenanceBitmapVersion,
    ];

    /// The 7 optional keys. Absent means "not configured". A manifest row
    /// under the key `index_composition_policy` is not a `ManifestKey`: it is
    /// left in place and ignored.
    pub const OPTIONAL: [ManifestKey; 7] = [
        ManifestKey::FederationGroupID,
        ManifestKey::MiningPatternsHash,
        ManifestKey::TinyModelID,
        ManifestKey::TinyModelTrainingCorpusSize,
        ManifestKey::OperationalBitmapLayouts,
        ManifestKey::Ed25519PublicKey,
        ManifestKey::Ed25519PrivateKeyWrapped,
    ];
}
