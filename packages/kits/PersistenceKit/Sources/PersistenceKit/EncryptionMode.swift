import Foundation

public enum EncryptionMode: Sendable, Equatable {
    /// Mode 1 — plaintext at rest; encryption happens only at the share
    /// fence. The content column is stored verbatim and crypto is a no-op.
    case plaintext
    /// Mode 2 — per-row content ciphertext under a per-row or per-estate
    /// key; the row carries the key identifier.
    case rowEncryption
    /// Mode 3 — whole-database at-rest encryption under a per-install key
    /// (hardware-wrapped where available). On Apple the entire SQLite file —
    /// schema included — is encrypted by SQLCipher at the connection layer via
    /// `PRAGMA key`; the per-row content seam is a no-op for this mode because
    /// the file itself, schema and content, is ciphertext on disk.
    case fullDatabase
    case off
}
