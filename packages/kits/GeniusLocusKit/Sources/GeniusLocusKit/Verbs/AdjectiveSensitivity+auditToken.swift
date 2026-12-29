// AdjectiveSensitivity+auditToken.swift
//
// The tier token the sensitivity-unlock audit writers stamp into `fieldPath`.

import Foundation
import LocusKit
import SubstrateTypes

extension AdjectiveSensitivity {
    /// The `fieldPath` token stamped onto a sensitivity-unlock audit
    /// entry — mirrors the federation seam's "custody-mode token in
    /// fieldPath" convention (GeniusLocusKit+GrantSurface.swift). Only `.restricted` and
    /// `.secret` are ever passed by the sensitivity-unlock callers; the
    /// other two cases are covered for exhaustiveness, not because a
    /// grant is ever issued for them.
    var auditToken: String {
        switch self {
        case .normal: return "normal"
        case .elevated: return "elevated"
        case .restricted: return "restricted"
        case .secret: return "secret"
        }
    }
}
