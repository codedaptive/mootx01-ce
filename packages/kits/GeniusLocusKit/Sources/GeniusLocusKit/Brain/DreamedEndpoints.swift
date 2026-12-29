import Foundation
import LocusKit

/// The placement of both endpoint drawers, or the first endpoint without one.
enum DreamedEndpoints {
    case placed(source: (wing: String, room: String), target: (wing: String, room: String))
    case missing(drawerID: String)
}
