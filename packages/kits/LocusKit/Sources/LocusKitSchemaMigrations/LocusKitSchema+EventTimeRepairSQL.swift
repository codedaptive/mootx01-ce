import LocusKit

extension LocusKitSchema {
    static let eventTimeRepairSQL =
        "UPDATE \"drawers\" SET \"eventTime\" = \"filedAt\" WHERE \"eventTime\" IS NULL"
}
