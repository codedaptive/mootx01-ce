import Foundation

extension InstalledModelPackage {
    /// One pinned file: a package-relative path, its sha256 and its size.
    public struct File: Equatable, Sendable {
        public let path: String
        public let sha256: String
        public let bytes: Int64
        /// Stores the pin as given; no value is checked here.
        /// `InstalledModelPackage.init(id:kind:runtime:archiveSHA256:weightsID:files:)`
        /// checks the path, digest and size.
        public init(path: String, sha256: String, bytes: Int64) {
            self.path = path; self.sha256 = sha256; self.bytes = bytes
        }
    }
}
