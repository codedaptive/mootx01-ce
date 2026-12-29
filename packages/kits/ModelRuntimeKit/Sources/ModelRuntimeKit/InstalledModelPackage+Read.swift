import Foundation

extension InstalledModelPackage {
    /// The record at the root of `directory`, or nil when it has none.
    ///
    /// - Throws: `InstalledModelPackageError` for a record that is not a
    ///   regular file, is oversized, or does not validate.
    public static func read(directory: URL) throws -> InstalledModelPackage? {
        let url = directory.appendingPathComponent(fileName)
        guard let attributes = try? FileManager.default.attributesOfItem(atPath: url.path) else { return nil }
        guard attributes[.type] as? FileAttributeType == .typeRegular,
              let size = attributes[.size] as? Int, size <= maximumBytes else {
            throw InstalledModelPackageError("model package record is not a regular file within its size bound")
        }
        guard let data = try? Data(contentsOf: url) else { throw InstalledModelPackageError("model package record is unreadable") }
        return try InstalledModelPackage(data: data)
    }
}
