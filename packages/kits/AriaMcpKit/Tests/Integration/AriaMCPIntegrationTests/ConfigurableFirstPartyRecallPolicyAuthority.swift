// The integration tests' recall-policy authority: it answers every caller with
// the policy it was built with.

@testable import AriaMCP

struct ConfigurableFirstPartyRecallPolicyAuthority: FirstPartyRecallPolicyAuthority {
    let policy: FirstPartyRecallPolicy
    func currentFirstPartyRecallPolicy(for caller: FirstPartyProviderCallContext) async -> FirstPartyRecallPolicy {
        policy
    }
}
