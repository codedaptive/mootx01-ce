// ARIA_MCPDispatcher+UnlockGrantAuthority.swift

import Foundation

extension ARIA_MCPDispatcher {
    /// The default authority over `ledger`, on the wall clock. The control
    /// endpoints stamp grants with the same wall clock (`HTTPServer`), so a
    /// grant's expiry and this read agree.
    static func unlockGrantAuthority(
        _ ledger: SensitivityGrantLedger
    ) -> FirstPartyUnlockGrantRecallPolicyAuthority {
        FirstPartyUnlockGrantRecallPolicyAuthority(ledger: ledger, now: { Date() })
    }
}
