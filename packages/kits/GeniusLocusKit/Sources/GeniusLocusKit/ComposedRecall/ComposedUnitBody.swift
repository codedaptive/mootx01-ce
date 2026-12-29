/// One hydrated unit: the unit, the bodies of its members in member order
/// up to the unit's budget, and the member the budget cut.
public struct ComposedUnitBody: Sendable, Equatable, Codable {
    /// The unit as `pick` returned it (scores and `replacedBy` intact).
    public let unit: ComposedUnit
    /// Member bodies, in member order, until the budget was spent. A member
    /// the frame withheld has no body here and spends no budget.
    public let bodies: [ComposedMemberBody]
    /// The first member whose body did not fit the remaining budget; nil
    /// when every admitted member fit.
    public let cutMemberID: String?

    /// Memberwise initializer.
    public init(unit: ComposedUnit, bodies: [ComposedMemberBody], cutMemberID: String?) {
        self.unit = unit
        self.bodies = bodies
        self.cutMemberID = cutMemberID
    }
}
