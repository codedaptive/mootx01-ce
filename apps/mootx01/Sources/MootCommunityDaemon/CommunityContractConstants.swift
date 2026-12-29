// CommunityContractConstants.swift
// Frozen community-contract constants.
//
// These constants mirror the corresponding fields in
// apps/mootx01/Contracts/community-1.1/contract.json. They are embedded here so
// the daemon can answer `moot_community_contract_identity` without
// reading the contracts directory at runtime.
//
// `fixtureDigest` is verified by the digest test in CommunityContractTests, which
// recomputes the SHA-256 fixture-bundle digest using the same algorithm
// as verify_contract.py and asserts it equals the frozen value here AND
// equals the golden value in apps/mootx01/Contracts/community-1.1/fixture-bundle.sha256.
//
// DO NOT edit these constants without also running verify_contract.py to
// confirm the digest is still correct. A mismatch between the embedded
// constant and the live fixture files is caught immediately by the test
// suite and blocks the build.

/// Frozen constants for the community/1.1 contract, matching
/// apps/mootx01/Contracts/community-1.1/contract.json exactly.
public enum CommunityContractConstants {

    /// JSON-LD-style identifier for this contract family.
    /// Source: apps/mootx01/Contracts/community-1.1/contract.json "contractID".
    public static let contractID = "com.simple-machines.mootx01.community"

    public static let contractVersion = "1.4.0"

    /// The hash algorithm used for the fixture-bundle digest.
    /// Source: apps/mootx01/Contracts/community-1.1/contract.json "fixtureDigestAlgorithm".
    public static let fixtureDigestAlgorithm = "sha256"

    public static let fixtureDigest =
        "698a528364a17ba98e5376ac194704a500d4520cbc03958de9532a6291d9e27b"
}
