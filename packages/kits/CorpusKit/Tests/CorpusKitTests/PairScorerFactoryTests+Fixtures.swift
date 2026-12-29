// PairScorerFactoryTests fixtures shared by the split files of the suite declared in PairScorerFactoryTests.swift.

import Testing
import Foundation
@testable import CorpusKit
@testable import CorpusKitProviders
import CorpusKitTestSupport

extension PairScorerFactoryTests {
    static func scratchDirectory() throws -> URL {
        let dir = TestScratch.directory
            .appendingPathComponent("pair-factory-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        return dir
    }

    /// `<assets>/apple` when `MOOT_CROSS_ENCODER_ASSETS` names a build output root.
    static var packagedAppleDirectory: URL? {
        guard let root = ProcessInfo.processInfo.environment["MOOT_CROSS_ENCODER_ASSETS"], !root.isEmpty else {
            return nil
        }
        let dir = URL(fileURLWithPath: root, isDirectory: true).appendingPathComponent("apple", isDirectory: true)
        return FileManager.default.fileExists(atPath: dir.path) ? dir : nil
    }
}
