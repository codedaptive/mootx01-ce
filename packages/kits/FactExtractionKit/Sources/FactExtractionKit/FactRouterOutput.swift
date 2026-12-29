import Foundation

/// One record's routing in one group.
public struct FactRouterOutput: Sendable, Equatable {
    /// Every scored template's bin before the ceiling; nil = not a candidate.
    public let bins: [String: Int?]
    /// The send list: bin 1, then 2, then 3, each by `sort` descending, ties by
    /// template index, cut at the ceiling. Fewer candidates send fewer.
    public let send: [FactRoutedTemplate]
    /// The templates sent per bin (index 0 = bin 1): bit i = the template at
    /// index i of the group's templates.
    public let bitmaps: [Int64]
}
