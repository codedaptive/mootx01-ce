use sqlcipher::{VendoredEngineVersion, VendoredEngineVersionError};

pub const H: &str = "include/sqlite3.h";
pub const C: &str = "sqlite3.c";
pub const HEADER: &str = "#define SQLITE_VERSION        \"3.54.1\"\n#define SQLITE_VERSION_NUMBER 3054001\n";
pub const AMALGAMATION: &str = "#define CIPHER_VERSION_NUMBER 4.21.0\n#define CIPHER_VERSION_BUILD community\n";

pub fn version(sqlite: &str, number: i32, cipher: &str) -> Result<VendoredEngineVersion, VendoredEngineVersionError> {
    Ok(VendoredEngineVersion {
        sqlite_version: sqlite.to_string(),
        sqlite_version_number: number,
        cipher_version: cipher.to_string(),
    })
}

pub fn missing(name: &str, file: &str) -> Result<VendoredEngineVersion, VendoredEngineVersionError> {
    Err(VendoredEngineVersionError::MissingDefine { name: name.to_string(), file: file.to_string() })
}

pub fn not_an_i32(value: &str) -> Result<VendoredEngineVersion, VendoredEngineVersionError> {
    Err(VendoredEngineVersionError::NotAnI32 {
        name: "SQLITE_VERSION_NUMBER".to_string(),
        value: value.to_string(),
        file: H.to_string(),
    })
}
