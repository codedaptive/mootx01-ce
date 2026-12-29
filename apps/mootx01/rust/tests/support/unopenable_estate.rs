//! Creates an estate that does not open, for tests of failures to open an
//! estate: its database file holds bytes that are not SQLite, and its install
//! key path (`db.key` beside it) holds a directory. Key loading refuses an
//! occupied key path (K-3) before it looks for a backup, so no open of this
//! estate reaches a key backup folder.

use std::path::Path;

pub fn write_unopenable_estate(database_path: &Path) {
    let directory = database_path.parent().unwrap();
    std::fs::create_dir_all(directory.join(persistence_kit::INSTALL_KEY_FILE)).unwrap();
    std::fs::write(database_path, b"not a SQLite database").unwrap();
}
