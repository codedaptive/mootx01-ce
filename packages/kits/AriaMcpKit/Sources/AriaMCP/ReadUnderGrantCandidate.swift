import Foundation
import LocusKit

/// A drawer a read under a live sensitivity grant is about to serve: its
/// stored id and its own adjective sensitivity. Only a restricted or secret
/// drawer is admitted past the default `.elevated` ceiling by the grant, so
/// only those need a read-under-grant audit row before they are served.
struct ReadUnderGrantCandidate: Sendable, Equatable {
    let id: String
    let sensitivity: AdjectiveSensitivity

    /// `true` when serving this drawer depends on the live grant.
    var needsAudit: Bool {
        switch sensitivity {
        case .restricted, .secret: true
        case .normal, .elevated: false
        }
    }
}
