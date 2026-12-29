import Foundation

extension EstateEncryptionMigrator {
    /// The plaintext SQLite file magic: ASCII "SQLite format 3" plus the
    /// terminating zero byte, 16 bytes total. A SQLCipher database encrypts page
    /// 1 including this header, so its first 16 bytes are ciphertext and never
    /// match. This is the authoritative plaintext check.
    public static let plaintextSQLiteMagic: [UInt8] =
        Array("SQLite format 3".utf8) + [0x00]

    /// The flags of the header open in `detectEstateFileState`. Links are
    /// followed, so a link to a plaintext database reads as plaintext.
    /// `O_NONBLOCK` keeps a link to a FIFO with no writer from blocking the
    /// open. `O_NOCTTY` (R-67) keeps a link to a terminal from making that
    /// terminal this process's controlling terminal; the `fstat` gate refuses a
    /// terminal before any read. `O_CLOEXEC` keeps the descriptor out of any
    /// child process started while the estate is being classified.
    static let estateHeaderOpenFlags: Int32 = O_RDONLY | O_NONBLOCK | O_NOCTTY | O_CLOEXEC

    /// The flags of the key-file read in `readNoFollow`. `O_NOFOLLOW` makes
    /// the kernel refuse a link at the last path component, where the header
    /// open follows it. `O_NONBLOCK` and `O_CLOEXEC` are the same as in
    /// `estateHeaderOpenFlags`. `O_NOCTTY` is not set here: R-67 names only the
    /// classification open.
    static let keyFileOpenFlags: Int32 = O_RDONLY | O_NOFOLLOW | O_NONBLOCK | O_CLOEXEC
}
