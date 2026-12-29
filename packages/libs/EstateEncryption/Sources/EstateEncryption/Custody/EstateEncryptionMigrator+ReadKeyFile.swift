import Foundation

#if MOOTX01_HARNESS_KEYFILE
extension EstateEncryptionMigrator {
    /// The outcome of reading a key file that `lstat` reported as regular. The two
    /// failures stay apart because they differ in what is known of the file: a file
    /// that was read and is the wrong length holds no usable key, while one that
    /// could not be read may hold any key (R-237).
    enum KeyFileRead {
        case key(Data)
        /// The open or read failed, so the file's bytes are unknown. The string is
        /// the `the key file cannot be read: <os>` entry of the phrase table.
        case unreadable(String)
        /// The file was read in full and is not `installKeyByteCount` bytes. The
        /// string is the `the key file is <n> bytes, expected 32` entry of the
        /// phrase table.
        case wrongLength(String)
    }

    static func readKeyFile(_ url: URL) -> KeyFileRead {
        let bytes: Data
        do {
            bytes = try readNoFollow(url)
        } catch {
            return .unreadable(InstallKeyPhrase.keyFileUnreadable(osErrorText(error)))
        }
        guard bytes.count == installKeyByteCount else {
            return .wrongLength(InstallKeyPhrase.keyFileLength(bytes.count))
        }
        return .key(bytes)
    }
}
#endif
