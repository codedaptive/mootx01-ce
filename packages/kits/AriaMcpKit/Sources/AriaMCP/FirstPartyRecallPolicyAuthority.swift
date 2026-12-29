// FirstPartyRecallPolicyAuthority.swift

/// Daemon-owned source for the policy attached to a verified first-party call
/// (the dispatcher holds one for Community calls and one for stable provider
/// calls). It must not read request arguments, so callers cannot select recall
/// authority.
public protocol FirstPartyRecallPolicyAuthority: Sendable {
    func currentFirstPartyRecallPolicy(
        for caller: FirstPartyProviderCallContext
    ) async -> FirstPartyRecallPolicy
}
