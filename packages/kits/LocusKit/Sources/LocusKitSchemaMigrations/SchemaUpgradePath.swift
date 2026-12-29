public enum SchemaUpgradePath: Equatable, Sendable {
    case fresh
    case upgrade(from: Int)
    case current
    case unsupported(found: Int)
}
