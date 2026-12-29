use crate::vendored_define::vendored_define;
use crate::{VendoredEngineVersion, VendoredEngineVersionError};

impl VendoredEngineVersion {
    /// Reads the engine versions from the text of `sqlite3.h` (`header`) and
    /// `sqlite3.c` (`amalgamation`); errors name the define and the path given.
    pub fn from_sources(
        header: &str,
        header_path: &str,
        amalgamation: &str,
        amalgamation_path: &str,
    ) -> Result<VendoredEngineVersion, VendoredEngineVersionError> {
        let number = vendored_define(header, header_path, "SQLITE_VERSION_NUMBER")?;
        let sqlite_version_number =
            number
                .parse()
                .map_err(|_| VendoredEngineVersionError::NotAnI32 {
                    name: "SQLITE_VERSION_NUMBER".to_string(),
                    value: number.clone(),
                    file: header_path.to_string(),
                })?;
        let cipher_number = vendored_define(amalgamation, amalgamation_path, "CIPHER_VERSION_NUMBER")?;
        let cipher_build = vendored_define(amalgamation, amalgamation_path, "CIPHER_VERSION_BUILD")?;
        let sqlite_version = vendored_define(header, header_path, "SQLITE_VERSION")?;
        Ok(VendoredEngineVersion {
            sqlite_version: sqlite_version.trim_matches('"').to_string(),
            sqlite_version_number,
            cipher_version: format!("{cipher_number} {cipher_build}"),
        })
    }
}
