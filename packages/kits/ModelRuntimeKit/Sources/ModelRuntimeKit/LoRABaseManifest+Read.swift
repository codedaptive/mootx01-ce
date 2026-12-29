import Foundation

extension LoRABaseManifest {
    public static func read(directory: URL) throws(LoRARefusal) -> LoRABaseManifest {
        let record: InstalledModelPackage?
        let data: Data
        do {
            record = try InstalledModelPackage.read(directory: directory)
            try record?.verify(directory: directory)
        } catch { throw .malformedBaseManifest(reason: "install record: \(error)") }
        if let record, !record.files.contains(where: { $0.path == fileName }) {
            throw .malformedBaseManifest(reason: "\(fileName) is not listed in the install record")
        }
        do { data = try Data(contentsOf: directory.appendingPathComponent(fileName)) }
        catch { throw .malformedBaseManifest(reason: "\(fileName) is unreadable: \(error.localizedDescription)") }
        return try LoRABaseManifest(data: data)
    }
}
