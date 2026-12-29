import Foundation
import MootProductIdentity
import OSLog
import GeniusLocusKit
import LocusKit

// VaultBridge.receiptAgentName, the diary actor name audit receipts are filed under.
extension VaultBridge {

    // MARK: - Audit receipts

    /// Actor name receipts are filed under. Receipts are read back via
    /// `GeniusLocusKit.readDiaryEntries(in:agentName:lastN:now:)` with this name.
    public static let receiptAgentName = "vaultkit"
}
