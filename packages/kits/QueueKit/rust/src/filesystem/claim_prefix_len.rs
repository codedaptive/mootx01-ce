// CLAIM_PREFIX_LEN: the length of a claim-name prefix (QUEUEKIT_SPEC I-3).

/// Length of the claim-name prefix: 32 lowercase hex chars (a hyphenless
/// UUIDv4) plus one `-` separator. A claimed-in-progress file is named
/// `claim/<32hex>-<original filename>`; stripping exactly this many bytes
/// recovers the original name. The value is a protocol constant; see
/// QUEUEKIT_SPEC I-3.
pub(super) const CLAIM_PREFIX_LEN: usize = 33;
