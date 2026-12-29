import Foundation

extension GrantError: LocalizedError {
    /// The fix-it for `legacyWireForm`, which names `mootx01 upgrade`, and for
    /// `unconvertedWireForm`, which tells the owner to re-issue the grant;
    /// `nil` (the default description) for every other case.
    public var errorDescription: String? {
        switch self {
        case .legacyWireForm(let column): return GrantWireForm.legacyFixIt(column: column)
        case .unconvertedWireForm(let id, let column): return GrantWireForm.unconvertedFixIt(id: id, column: column)
        default: return nil
        }
    }
}
