/// The user's authority over the memory mutations: accepting a memory,
/// confirming one that is still a proposal, and settling a tunnel review
/// (accept, or a reject that withdraws permanently). A memory-operation context
/// that carries one decides as the user (`AriaV2MemoryUserOnlyGate.isTrustedUser`);
/// it is the only source of that authority, and no caller id, server identity
/// or other string confers it.
///
/// The initializer is `internal`, so no code outside the AriaMCP module can
/// make one. Inside the module, only the first-party trusted-user session at
/// `.noGrant` attaches it (`FirstPartyProviderCallContext.reviewContext`).
public struct AriaV2TrustedUser: Sendable, Equatable {
    init() {}
}
