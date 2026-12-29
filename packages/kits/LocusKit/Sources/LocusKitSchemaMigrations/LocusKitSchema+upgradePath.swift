import LocusKit

extension LocusKitSchema {
    public static let supportedUpgradeFloor = 10

    public static func upgradePath(storedVersion: Int) -> SchemaUpgradePath {
        switch storedVersion {
        case 0: return .fresh
        case supportedUpgradeFloor, 19, 20, 21, 22, 23, 24: return .upgrade(from: storedVersion)
        case version: return .current
        default: return .unsupported(found: storedVersion)
        }
    }
}
