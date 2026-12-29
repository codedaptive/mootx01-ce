// The memory-operation context a first-party `moot_review_tunnel`,
// `moot_update_memory` or `moot_confirm_memory` call runs under. A trusted-user
// session at the `.noGrant` policy decides as the user: its context carries an
// `AriaV2TrustedUser`, so its edge activations, memory acceptances and proposal
// confirmations carry the user's authority. A trusted-user session whose policy
// was narrowed for the call (`withRecallPolicy`), and every other session, runs
// under its own caller id with no user authority.

extension FirstPartyProviderCallContext {
    /// `base.actingAsTrustedUser(_:)` (every field kept, `grantID` included,
    /// and `callerID` set to the user's audit spelling) when this session
    /// reviews as the trusted user and its recall policy is `.noGrant`; `base`
    /// unchanged otherwise. `reviewsAsTrustedUser` alone is not enough because
    /// `withRecallPolicy` keeps it on a narrowed call.
    func reviewContext(_ base: AriaV2MemoryOperationContext) -> AriaV2MemoryOperationContext {
        guard reviewsAsTrustedUser, recallPolicy == .noGrant else { return base }
        return base.actingAsTrustedUser(AriaV2TrustedUser())
    }
}
