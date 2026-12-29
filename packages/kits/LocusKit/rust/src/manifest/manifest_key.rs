// MARK: - ManifestKey

/// Typed key constants for the v1 manifest key-value table.
///
/// The raw string is the exact value stored in the `manifest.key` column.
/// `as_str` returns it; `from_str` decodes a row's key column back to the
/// typed case. Unknown strings return `None`: the caller treats such a row as
/// a forward-schema entry it does not know how to interpret.
///
/// All 25 cases (18 required, 7 optional) are listed in declaration order.
/// Must stay identical to the other port's declaration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ManifestKey {
    // Required keys (18)
    ManifestVersion,
    SchemaVersion,
    EstateUUID,
    EstateName,
    OwnerIdentifier,
    LatticeCitation,
    FrameworkProfile,
    FrameworkProfileDefinition,
    ZoomWindowLow,
    ZoomWindowHigh,
    AccessPosture,
    ProvenanceDefaults,
    ActiveStorageMode,
    TablesPresent,
    CreatedAt,
    LastModified,
    BitmapLayoutVersion,
    ProvenanceBitmapVersion,

    // Optional keys (7)
    FederationGroupID,
    MiningPatternsHash,
    TinyModelID,
    TinyModelTrainingCorpusSize,
    OperationalBitmapLayouts,

    /// The estate's Ed25519 (Curve25519 signing) public key, base64 of
    /// the raw 32-byte representation. Generated on first open. It is the
    /// estate's federation identity for signing grants. No wrapping layer for
    /// the private key exists (see `Ed25519PrivateKeyWrapped`). Per the
    /// ConvergenceKit replication surface.
    Ed25519PublicKey,

    /// Reserved seam for a future hardware/OS-wrapped Ed25519 private
    /// signing key. The Rust LocusKit manifest must not store raw private
    /// key bytes here: `manifest.value` is ordinary metadata and is not
    /// protected by row encryption.
    Ed25519PrivateKeyWrapped,
}
