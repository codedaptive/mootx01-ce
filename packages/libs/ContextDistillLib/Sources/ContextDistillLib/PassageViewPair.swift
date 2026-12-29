// The plain and query-ordered passage views of one body.

import Foundation

public struct PassageViewPair: Codable, Equatable, Sendable {
    public let plain: PassageViewResult
    public let ordered: PassageViewResult
}
