import Foundation

#if MOOTX01_HARNESS_KEYFILE
extension EstateEncryptionMigrator {
    /// An install key and where it came from. Its description and debug
    /// description redact the key bytes, so
    /// interpolating, printing or dumping a loaded key never shows them.
    public struct LoadedInstallKey: Equatable, Sendable,
        CustomStringConvertible, CustomDebugStringConvertible, CustomReflectable
    {
        /// The 32 raw key bytes. Never log or embed in an error.
        public let key: Data
        /// Which custody path produced `key`.
        public let source: InstallKeySource

        /// A loaded key. `key` is `installKeyByteCount` bytes.
        public init(key: Data, source: InstallKeySource) {
            self.key = key
            self.source = source
        }

        /// `LoadedInstallKey(key: <32 bytes redacted>, source: keyFile)`.
        public var description: String {
            "LoadedInstallKey(key: <\(key.count) bytes redacted>, source: \(source))"
        }

        /// The same redacted text as `description`.
        public var debugDescription: String { description }

        /// A mirror without the key bytes, so `dump(_:)` and reflection-based
        /// printing redact them too.
        public var customMirror: Mirror {
            Mirror(self, children: [
                "key": "<\(key.count) bytes redacted>",
                "source": source,
            ])
        }
    }
}
#endif
