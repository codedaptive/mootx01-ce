import Foundation

extension RequiredModels {
    static func writeRecallCompression(_ package: Package, packageDirectory: URL, settingsDirectory: URL) -> [String] {
        let values = recallCompressionValues(package, packageDirectory: packageDirectory)
        guard !values.isEmpty else { return [] }
        do {
            return try setRecallCompression(values, settingsDirectory: settingsDirectory).map(\.line)
        } catch {
            return ["✗ recall_compression: the settings could not be written: \(error)"]
        }
    }
}
