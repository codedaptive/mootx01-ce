/// What `pick` returns from units arriving newest first.
public enum PickMode: String, Sendable, Equatable, Codable {
    /// The first units no other unit revises.
    case latest
    /// Every unit, oldest first.
    case trace
    /// The latest unit and the unit it replaced.
    case change
}
