/// The engine versions the vendored SQLCipher sources declare.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VendoredEngineVersion {
    /// `SQLITE_VERSION` from `sqlite3.h`, without its quotes.
    pub sqlite_version: String,
    /// `SQLITE_VERSION_NUMBER` from `sqlite3.h`.
    pub sqlite_version_number: i32,
    /// `CIPHER_VERSION_NUMBER` and `CIPHER_VERSION_BUILD` from `sqlite3.c`, joined by one space.
    pub cipher_version: String,
}
