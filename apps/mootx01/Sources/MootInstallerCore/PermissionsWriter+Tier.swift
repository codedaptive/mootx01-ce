// PermissionsWriter+Tier.swift
//
// The permission tier a tool's entry sits in.

import Foundation

extension PermissionsWriter {
    /// Default permission tier for a tool, by capability pattern.
    public enum Tier: String {
        case allow, ask, deny

        /// Rank for the most-restrictive-wins rule used when a tool's two
        /// namespace entries disagree: `deny` > `ask` > `allow`. Ordering a
        /// permission tier only ever means "how much does this restrict",
        /// so the rank lives on the tier rather than at each comparison
        /// site. Not part of the public surface — `mergeTiered` is the only
        /// caller.
        var restrictiveness: Int {
            switch self {
            case .allow: return 0
            case .ask: return 1
            case .deny: return 2
            }
        }
    }
}
