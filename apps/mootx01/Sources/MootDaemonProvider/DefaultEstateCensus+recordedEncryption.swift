import Foundation
import GeniusLocusKit

extension DefaultEstateCensus {

    public static func recordedEncryption(ofMainAt url: URL) -> EstateManifest.Encryption? {
        let main = url.standardizedFileURL
        let directory = main.deletingLastPathComponent()
        let record = (try? EstateCatalog.openFrozen())?.record(atDirectory: directory)
            ?? EstateRecord(name: directory.lastPathComponent, directory: directory)
        guard record.databaseURL.lastPathComponent == main.lastPathComponent,
              FileManager.default.fileExists(atPath: record.manifestURL.path) else { return nil }
        return try? EstateCatalog.readManifest(of: record).encryption
    }
}
