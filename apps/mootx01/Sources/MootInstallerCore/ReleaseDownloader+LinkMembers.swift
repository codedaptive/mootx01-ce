import Foundation

extension ReleaseDownloader {

    static func validateTarballLinks(tarballURL: URL) throws {
        let names = try tarListing(arguments: ["-tf", tarballURL.path], tarballURL: tarballURL)
            .components(separatedBy: .newlines).filter { !$0.isEmpty }
        let longLines = try tarListing(arguments: ["-tvf", tarballURL.path], tarballURL: tarballURL)
            .components(separatedBy: .newlines).filter { !$0.isEmpty }
        if let reason = unsafeLinkMemberReason(names: names, longLines: longLines) {
            throw UpgradeError.extractionFailed("archive \(tarballURL.lastPathComponent): \(reason)")
        }
    }
}
