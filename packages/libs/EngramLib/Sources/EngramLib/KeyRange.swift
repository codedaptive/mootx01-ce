/// A dealt run's inclusive first and last keys, and the number of keys dealt.
/// Equal keys can occur in more than one run.
public struct KeyRange<Key: Comparable & Sendable>: Sendable {
    public let low: Key
    public let high: Key
    public let count: Int
    /// Build a range from its bounds and deal count. The initializer checks
    /// nothing: `low`, `high` and `count` are stored as given.
    public init(low: Key, high: Key, count: Int) { self.low = low; self.high = high; self.count = count }
}
