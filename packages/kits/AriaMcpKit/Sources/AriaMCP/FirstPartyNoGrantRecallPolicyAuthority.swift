// FirstPartyNoGrantRecallPolicyAuthority.swift

/// Default for stable-provider calls in compositions with no explicit
/// first-party grant authority: the caller's own verified policy (`.noGrant`
/// for the owner, `.elevated` exportable-only for a restricted session). The
/// stable provider is not lifted by the sensitivity unlock grant: its executor
/// closes aggregate reads and the user's decisions under any policy other than
/// `.noGrant`, so a grant there would narrow the owner instead of widening it.
public struct FirstPartyNoGrantRecallPolicyAuthority: FirstPartyRecallPolicyAuthority {
    public init() {}

    public func currentFirstPartyRecallPolicy(
        for caller: FirstPartyProviderCallContext
    ) async -> FirstPartyRecallPolicy {
        caller.recallPolicy
    }
}
