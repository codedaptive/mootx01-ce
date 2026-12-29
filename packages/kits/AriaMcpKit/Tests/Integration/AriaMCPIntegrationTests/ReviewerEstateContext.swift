// The provider executor context that serves the first-party reviewer fixture's estate session.

@testable import AriaMCP

struct ReviewerEstateContext: FirstPartyProviderExecutorContext {
    let session: FirstPartyProviderEstateSession
    func currentEstateSession() async throws -> FirstPartyProviderEstateSession { session }
}
