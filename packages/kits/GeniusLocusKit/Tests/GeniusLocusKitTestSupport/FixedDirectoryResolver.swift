import Foundation
import GeniusLocusKit

public struct FixedDirectoryResolver: ModelDirectoryResolving {
    public let directory: URL

    /// Use the same directory for every model ID.
    public init(directory: URL) {
        self.directory = directory
    }

    /// Return the configured directory without probing the filesystem.
    public func encoderModelDirectory(for modelID: String) -> URL? { directory }
}
