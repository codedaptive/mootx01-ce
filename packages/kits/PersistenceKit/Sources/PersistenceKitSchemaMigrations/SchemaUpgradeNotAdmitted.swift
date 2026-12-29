public struct SchemaUpgradeNotAdmitted: Error, Sendable, Equatable, CustomStringConvertible {
    public init() {}

    public var description: String {
        "schema upgrade refused: not admitted by the upgrader; run mootx01 upgrade"
    }
}
