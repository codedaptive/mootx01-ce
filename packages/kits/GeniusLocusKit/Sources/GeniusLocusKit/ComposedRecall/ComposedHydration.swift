/// The hydrated units and the count of member rows the frame's sensitivity
/// ceiling withheld.
public struct ComposedHydration: Sendable, Equatable, Codable {
    /// The units, in the order given.
    public let units: [ComposedUnitBody]
    /// Member rows withheld by the frame's default sensitivity ceiling.
    public let withheld: Int

    /// Memberwise initializer.
    public init(units: [ComposedUnitBody], withheld: Int) {
        self.units = units
        self.withheld = withheld
    }
}
