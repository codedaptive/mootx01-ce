import Foundation

extension EstateCatalog {
    /// True only when the record's manifest path is a regular file of zero bytes. False for an absent path, a
    /// non-empty file, and anything that is not a regular file. A symbolic link at the manifest path is not
    /// followed, so it answers false whatever it points to.
    public static func manifestIsEmpty(_ record: EstateRecord) -> Bool {
        guard let attributes = try? FileManager.default.attributesOfItem(atPath: record.manifestURL.path),
              attributes[.type] as? FileAttributeType == .typeRegular else { return false }
        return (attributes[.size] as? NSNumber)?.uint64Value == 0
    }
}
