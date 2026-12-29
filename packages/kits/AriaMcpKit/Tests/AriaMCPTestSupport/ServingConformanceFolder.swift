import Foundation
import ServingLib

package struct ServingConformanceFolder: ConformanceVectorFolder {
    let folder: URL

    package init(testFile: String = #filePath) {
        folder = URL(fileURLWithPath: testFile)
            .deletingLastPathComponent()
            .appendingPathComponent("../ServingConformance")
            .standardizedFileURL
    }

    package func vectorFiles() throws -> [String: Data] {
        let names = try FileManager.default.contentsOfDirectory(atPath: folder.path).filter { $0.hasSuffix(".json") }
        return try Dictionary(uniqueKeysWithValues: names.map { name in
            (name, try Data(contentsOf: folder.appendingPathComponent(name)))
        })
    }
}
