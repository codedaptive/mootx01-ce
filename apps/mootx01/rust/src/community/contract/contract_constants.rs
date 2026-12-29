//! The Community contract's identity constants and the community tool
//! namespace (Swift CommunityContractConstants).

/// Contract family identifier (contract.json "contractID").
pub const CONTRACT_ID: &str = "com.simple-machines.mootx01.community";
/// Contract definition version (contract.json "contractVersion").
pub const CONTRACT_VERSION: &str = "1.4.0";
/// Hash algorithm of the fixture-bundle digest (contract.json "fixtureDigestAlgorithm").
pub const FIXTURE_DIGEST_ALGORITHM: &str = "sha256";
/// SHA-256 of the contract's fixture bundle; equals
/// apps/mootx01/Contracts/community-1.1/fixture-bundle.sha256.
pub const FIXTURE_DIGEST: &str = "698a528364a17ba98e5376ac194704a500d4520cbc03958de9532a6291d9e27b";

/// The prefix of every name in the community tool namespace.
pub(crate) const TOOL_PREFIX: &str = "moot_community_";
