import Foundation

extension EstateOpenPosture {
    package static func manifestEncryption(_ record: EstateRecord) throws -> EstateManifest.Encryption? {
        do {
            if FileManager.default.fileExists(atPath: record.manifestURL.path), !EstateCatalog.manifestIsEmpty(record) {
                return try EstateCatalog.readManifest(of: record).encryption
            }
            try EstateCatalog.verifyFilesStayInside(record)
            return nil
        } catch let error as EstateCatalogError {
            throw Error.manifestRefused(error)
        }
    }
}
