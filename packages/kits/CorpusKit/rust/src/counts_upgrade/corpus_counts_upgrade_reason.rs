// corpus_counts_upgrade_reason.rs: the `CorpusCountsUpgradeReason` enum.

/// Upgrade decision evidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CorpusCountsUpgradeReason {
    /// Stock retired RI codec-one frame.
    StockRetiredRI,
    /// Stock retired LSA codec-one frame.
    StockRetiredLSA,
    /// Current provider generation.
    CurrentGeneration,
    /// Identity is outside the stock retired allowlist.
    UnsupportedIdentity,
    /// Magic or format is not the retired codec.
    UnsupportedFormat,
    /// Empty invalidation marker.
    Sentinel,
    /// Embedded stock seed differs.
    SeedMismatch,
    /// Embedded generation differs from its row key.
    IdentityMismatch,
    /// Frozen frame validation failed.
    MalformedFrame,
    /// Raw exact-generation references prevent deletion.
    ReferencesPresent,
}
