import Foundation
import PersistenceKit
import Testing
@testable import GeniusLocusKit
@_spi(Testing) import GeniusLocusKit

extension EstateOpenPostureTests {

    enum UnderTreeEntry: String, CaseIterable, Sendable {
        case resolveRegistered, resolveTransient, provideKey
    }

    func underTreeRefusalText(_ home: URL, _ estate: URL) -> String {
        "refused: \(estate.path) is inside \(home.appendingPathComponent(".mootx01").path), which uninstall removes; choose a path outside it"
    }

    @Test(arguments: UnderTreeEntry.allCases)
    func newEstateRefusedUnderTree(entry: UnderTreeEntry) throws {
        let custody = InMemoryEstateKeyCustody()
        let home = try makeTempDirectory()
        defer { cleanup(home) }
        let estate = home.appendingPathComponent(".mootx01/estates/work", isDirectory: true)
        let databaseURL = estate.appendingPathComponent("estate.sqlite")

        let error = #expect(throws: EstateOpenPosture.Error.self) {
            try EstateCatalog.$scopedInstallTreeHome.withValue(home) {
                switch entry {
                case .resolveRegistered:
                    _ = try EstateOpenPosture.resolveWithKeyOrigin(
                        databaseURL: databaseURL, registered: true, manifest: nil, custody: custody)
                case .resolveTransient:
                    _ = try EstateOpenPosture.resolveWithKeyOrigin(
                        databaseURL: databaseURL, registered: false, manifest: nil, custody: custody)
                case .provideKey:
                    _ = try EstateOpenPosture.provideKeyWithOrigin(databaseURL: databaseURL, manifest: nil, custody: custody)
                }
            }
        }
        guard case .newEstateRefused(.insideInstallTree) = error else {
            Issue.record("expected newEstateRefused(insideInstallTree), got \(String(describing: error))")
            return
        }
        #expect(error?.description == underTreeRefusalText(home, estate))
        #expect(!FileManager.default.fileExists(atPath: estate.path), "the refusal created the estate directory")
        #expect(throws: (any Error).self, "the refusal minted a key") {
            _ = try EstateOpenPosture.existingKey(databaseURL: databaseURL, custody: custody)
        }
    }

    @Test func existingEstateStillOpensUnderTree() throws {
        let custody = InMemoryEstateKeyCustody()
        let home = try makeTempDirectory()
        defer { cleanup(home) }
        let estate = home.appendingPathComponent(".mootx01/estates/work", isDirectory: true)
        try FileManager.default.createDirectory(at: estate, withIntermediateDirectories: true)
        let databaseURL = estate.appendingPathComponent("estate.sqlite")
        var header = Data("SQLite format 3\u{0}".utf8)
        header.append(Data(count: 4080))
        try header.write(to: databaseURL)

        let resolved = try EstateCatalog.$scopedInstallTreeHome.withValue(home) {
            try EstateOpenPosture.resolveWithKeyOrigin(
                databaseURL: databaseURL, registered: true, manifest: nil, custody: custody)
        }
        #expect(resolved.posture == .existingPlaintext)
    }
}
