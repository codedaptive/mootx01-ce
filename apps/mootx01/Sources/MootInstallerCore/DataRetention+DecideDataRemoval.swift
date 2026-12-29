import Foundation

extension DataRetention {
    public static func decideDataRemoval(
        purge: Bool,
        yes: Bool,
        interactive: Bool,
        offer: () -> Bool,
        confirm: () -> Bool
    ) -> DataDecision {
        if !purge && !interactive {
            return .leave("estate data left in place (non-interactive; pass --purge to remove)")
        }
        if !purge && yes {
            return .leave("estate data left in place (--yes without --purge; pass --purge --yes to remove)")
        }
        if !purge && !offer() {
            return .leave("estate data left in place")
        }
        if purge && yes {
            return .trash
        }
        if !interactive {
            return .leave("estate data left in place (--purge needs --yes when non-interactive)")
        }
        return confirm() ? .trash : .aborted
    }
}
