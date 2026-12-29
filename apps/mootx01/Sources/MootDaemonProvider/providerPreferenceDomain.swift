// MARK: - MAC domain

/// The HKDF domain for the preference MAC key.
///
/// Distinct from `"MOOTX01-HANDOVER-LEASE-v1"` and
/// `"MOOTX01-MIGRATION-GRANT-v1"`.  A MAC computed under this domain cannot be
/// presented as a lease or grant MAC and vice versa — domain separation is the
/// cryptographic boundary.  Committed to the self-report digest so a domain
/// rename is a breaking change caught by the identity assertion.
public let providerPreferenceDomain = "MOOTX01-PROVIDER-PREFERENCE-v1"
