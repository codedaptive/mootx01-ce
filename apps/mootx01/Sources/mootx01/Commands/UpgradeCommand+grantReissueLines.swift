// UpgradeCommand+grantReissueLines.swift
//
// The lines the matrix-records step prints for grants its wire-form hop
// could not convert.

import Foundation

extension UpgradeCommand {
    /// The lines `mootx01 upgrade` prints for the grants the grant wire-form hop
    /// could not convert: one line per id, in the order given, then one
    /// instruction line. Empty input gives no lines, so a clean upgrade prints
    /// nothing. The hop stamps the estate 1.17 regardless and these grants fail
    /// closed at read, so this report is the only place the owner learns which
    /// grants to re-issue.
    static func grantReissueLines(_ ids: [String]) -> [String] {
        guard !ids.isEmpty else { return [] }
        let perGrant = ids.map {
            "  ⚠ grant \($0) was not converted to the 1.17 grant format and is refused until re-issued"
        }
        return perGrant + [
            "  ⚠ re-issue each grant listed above: issue a new grant with the same scope and lifetime to the same holder",
        ]
    }
}
