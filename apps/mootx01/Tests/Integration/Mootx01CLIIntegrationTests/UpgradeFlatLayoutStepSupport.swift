#if os(macOS)
import Foundation
@_spi(Testing) import GeniusLocusKit
import Mootx01TestSupport
import PersistenceKitSchemaMigrations
import Testing
@testable import mootx01

enum UpgradeFlatLayoutStepSupport {
    static let resumeAdvice = "Completed moves remain in place. Run the command again to resume."

    /// A scratch configuration directory holding a first-run catalog whose
    /// default record lives at `<root>/databases/default`.
    struct Scratch {
        let root: URL
        let record: EstateRecord

        init() throws {
            root = FileManager.default.temporaryDirectory
                .appendingPathComponent("upgrade-flat-layout-\(UUID().uuidString)", isDirectory: true)
            try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
            let root = root
            record = try EstateCatalog.$scopedConfigurationDirectory.withValue(root) {
                try #require(try EstateCatalog.create().record(named: EstateCatalog.defaultName))
            }
        }

        /// The flat database a 1.0.x install left in the configuration directory.
        /// Its content is never read by the paths these tests drive.
        var flatDatabase: URL { root.appendingPathComponent(EstateCatalogNames.database, isDirectory: false) }

        func writeFlatDatabase() throws {
            #expect(FileManager.default.createFile(atPath: flatDatabase.path, contents: Data("flat".utf8)))
        }

        /// Restore write permission on everything under the root, then remove it.
        func tearDown() {
            if let walker = FileManager.default.enumerator(atPath: root.path) {
                for case let relative as String in walker {
                    try? FileManager.default.setAttributes(
                        [.posixPermissions: 0o755], ofItemAtPath: root.appendingPathComponent(relative).path)
                }
            }
            try? FileManager.default.removeItem(at: root)
        }
    }

    static func adoptCapturingStdout(
        _ scratch: Scratch, relocateKey: @escaping FlatLayoutStep.RelocateKey = { _, _ in false }
    ) async throws -> (thrown: (any Error)?, stdout: String) {
        let capture = await MultiEstateMountCLI.capturingOutput { () -> Result<Void, any Error> in
            do {
                try await EstateCatalog.$scopedConfigurationDirectory.withValue(scratch.root) {
                    try await FlatLayoutStep.adopt(admission: mintSchemaUpgradeAdmission(), now: testNow, relocateKey: relocateKey)
                }
                return .success(())
            } catch {
                return .failure(error)
            }
        }
        if case .failure(let error) = capture.result { return (error, capture.stdout) }
        return (nil, capture.stdout)
    }
}
#endif
