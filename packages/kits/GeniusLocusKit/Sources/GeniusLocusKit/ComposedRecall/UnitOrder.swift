/// The unit time `orderUnits` orders by.
public enum UnitOrder: String, Sendable, Equatable, Codable {
    /// The unit's earliest member event time.
    case firstTime
    /// The unit's latest member event time.
    case lastTime
}
