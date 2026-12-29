/// A marker precondition failed, or an observer did not ship its marker in time.
public enum FederationObserverDrainError: Error, Sendable, Equatable {
    /// The first push-eligible manifest table without a marker, in manifest order.
    case missingMarker(table: String)
    /// A marker's primary key is neither a UUID value nor UUID text.
    case markerKeyNotUUID(table: String)
    /// The marker key already has an outbound entry, in either UUID spelling.
    case markerAlreadyQueued(table: String)
    /// The first marked table whose marker entry did not appear before the deadline.
    case timedOut(table: String)
}
