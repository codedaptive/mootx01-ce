// The first-party reviewer fixture: an estate session, its server identity, its dispatcher and one tunnel.

@testable import AriaMCP

/// An in-memory estate holding one proposed tunnel between two drawers, served
/// by a first-party provider dispatcher under a fixed recall policy.
struct FirstPartyReviewerFixture {
    let session: FirstPartyProviderEstateSession
    let identity: FirstPartyServerIdentity
    let dispatcher: ARIA_MCPDispatcher
    let tunnelID: String
}
