use std::path::Path;

use crate::VendoredEngineVersion;

/// Reads the engine versions from the vendored `sqlite3.h` and `sqlite3.c` at
/// run time. Panics when a file is unreadable or a define is missing or malformed.
pub fn vendored_engine_version() -> VendoredEngineVersion {
    let sources = Path::new(env!("CARGO_MANIFEST_DIR")).join("../Sources/SQLCipher");
    let header_path = sources.join("include/sqlite3.h");
    let amalgamation_path = sources.join("sqlite3.c");
    let read = |path: &Path| {
        std::fs::read_to_string(path)
            .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
    };
    VendoredEngineVersion::from_sources(
        &read(&header_path),
        &header_path.display().to_string(),
        &read(&amalgamation_path),
        &amalgamation_path.display().to_string(),
    )
    .unwrap_or_else(|e| panic!("{e}"))
}
