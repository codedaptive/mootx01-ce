// The first-party provider compatibility block the reviewer and manager-identity tests send.

import ServingLib
@testable import AriaMCP

/// The `first_party_provider` compatibility block the current catalog accepts.
var firstPartyCompatibility: JSONValue {
    .object([
        "contract_version": .string(FirstPartyProviderCatalog.contractVersion),
        "aria_supported_version": .string(FirstPartyProviderCatalog.supportedARIAVersion),
        "capability_digest": .string(FirstPartyProviderCatalog.capabilityDigest),
    ])
}
