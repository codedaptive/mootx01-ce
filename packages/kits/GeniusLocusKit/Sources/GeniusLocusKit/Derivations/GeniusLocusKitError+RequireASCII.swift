import Foundation

extension GeniusLocusKitError {
    /// Refuses a configured value that is not ASCII, naming the setting.
    /// The value becomes an envelope
    /// identifier (`producerDeviceId`, `packageId`) that every receiver
    /// refuses unless it is ASCII, so it is refused when it is set, not when
    /// an envelope is later built or read.
    static func requireASCII(_ value: String, setting: String) throws {
        guard value.utf8.allSatisfy({ $0 < 0x80 }) else {
            throw GeniusLocusKitError.invalidManifest(key: setting,
                detail: "must be ASCII: it becomes a derivation envelope identifier, which every receiver refuses unless it is ASCII")
        }
    }
}
