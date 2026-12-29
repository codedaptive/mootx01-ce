// MARK: - ManifestValues

/// A typed, read-only snapshot of the estate manifest. Obtained via
/// `DrawerStore::read_manifest`. Consumed by `Estate::manifest`.
///
/// ## Type choices
///
/// - Strings are owned (`String`) because the snapshot outlives the row
///   read that produced it.
/// - Integer fields are `i64`.
/// - Bitmap-typed fields (access_posture, provenance_defaults,
///   active_storage_mode) are `i64` per the schema's `bitmap` column
///   type.
/// - `Date` fields use `i64` Unix epoch milliseconds, the convention of
///   `audit_types.rs` and of the `TypedValue::Timestamp(i64)` shape in
///   persistence-kit. The SQLite column is TEXT ISO8601; the `i64` carries the
///   same instant without a calendar library at this layer.
/// - Optional fields are `Option<T>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestValues {
    // Required fields
    pub manifest_version: String,
    pub schema_version: String,
    pub estate_uuid: String,
    pub estate_name: String,
    pub owner_identifier: String,
    pub lattice_citation: String,
    pub framework_profile: String,
    /// Raw JSON string. Parsed by the consumer when needed.
    pub framework_profile_definition: String,
    pub zoom_window_low: i64,
    pub zoom_window_high: i64,
    /// Bitmap value.
    pub access_posture: i64,
    /// Bitmap value.
    pub provenance_defaults: i64,
    /// Bitmap value.
    pub active_storage_mode: i64,
    /// Comma-separated list of table names.
    pub tables_present: String,
    /// Unix epoch milliseconds (the stored text through the PersistenceKit codec).
    pub created_at: i64,
    /// Unix epoch milliseconds (the stored text through the PersistenceKit codec).
    pub last_modified: i64,
    pub bitmap_layout_version: String,
    pub provenance_bitmap_version: String,

    // Optional fields (None = absent / not configured)
    pub federation_group_id: Option<String>,
    pub mining_patterns_hash: Option<String>,
    pub tiny_model_id: Option<String>,
    pub tiny_model_training_corpus_size: Option<i64>,
    pub operational_bitmap_layouts: Option<String>,

    /// The estate's Ed25519 public key as base64 of the raw 32-byte
    /// representation, or None when the identity keypair has not been generated.
    pub ed25519_public_key: Option<String>,

    /// Reserved for a future hardware/OS-wrapped Ed25519 private key.
    /// Must remain absent unless a real wrapping layer is introduced.
    pub ed25519_private_key_wrapped: Option<String>,
}
