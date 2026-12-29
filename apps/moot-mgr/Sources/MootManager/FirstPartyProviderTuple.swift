// FirstPartyProviderTuple.swift
//
// The first-party provider tuple moot-mgr sends with every `tools/call` on the
// manager lane (FIRST_PARTY_PROVIDER_SPEC, provider 1.3.0).

/// The provider tuple a lane tool call names. `current` must match the daemon's
/// `FirstPartyProviderCatalog` (the values in AriaMcpKit's
/// `Tests/Conformance/first_party_provider_v1_vectors.json`); it is the one place
/// in moot-mgr to change when that catalog is bumped.
struct FirstPartyProviderTuple: Encodable, Equatable, Sendable {
    let contractVersion: String
    let ariaSupportedVersion: String
    let capabilityDigest: String

    enum CodingKeys: String, CodingKey {
        case contractVersion = "contract_version"
        case ariaSupportedVersion = "aria_supported_version"
        case capabilityDigest = "capability_digest"
    }

    /// The tuple of the provider catalog moot-mgr is built against.
    static let current = FirstPartyProviderTuple(
        contractVersion: "1.3.0",
        ariaSupportedVersion: "v2",
        capabilityDigest: "071b40ea4ca8c4f2df722d102e41ee643bc6c26a3bcdbb2b0a326a42f17c4e47"
    )
}
