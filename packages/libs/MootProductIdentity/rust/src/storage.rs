// storage.rs — on-disk names, and the configuration directory rule.

/// The product folder name under `%LOCALAPPDATA%` on Windows. Other
/// targets do not read it.
pub const APPLICATION_SUPPORT_FOLDER: &str = "com.mootx01.ce";
/// The folder under `${XDG_DATA_HOME:-~/.local/share}` on every non-Windows
/// target, macOS included: the program name, as every program under
/// `.local/share` is named. Pinned by the fixture (`storage.unixDataFolder`).
/// It decides which catalog a non-Windows install opens.
pub const UNIX_DATA_FOLDER: &str = "mootx01";
/// The lattice cache folder beside the product folder.
pub const LATTICE_FOLDER: &str = "com.mootx01.lattice";

/// The catalog file inside the configuration directory.
pub const CATALOG_FILE: &str = "estatecatalog.json";
/// The folder under the configuration directory that is the default
/// database location on first run.
pub const DATABASES_FOLDER: &str = "databases";
/// The primary estate's name.
pub const DEFAULT_ESTATE_NAME: &str = "default";
/// The estate database file inside an estate directory.
pub const ESTATE_DATABASE_FILE: &str = "estate.sqlite";

/// The community daemon's sidecar directory name, beside `estatecatalog.json`
/// in the configuration directory.
pub const COMMUNITY_DAEMON_FOLDER: &str = "community-daemon";
/// The per-user folder that holds the federation identity key files, one
/// per estate. It sits under the configuration directory beside
/// `databases`; `LATTICE_FOLDER` is named with it but sits under
/// Application Support. LocusKit never derives this path: the host passes
/// it in (R-219 item 2).
pub const IDENTITY_FOLDER: &str = "identity";

mod configuration_directory;
mod configuration_directory_from;
mod process_home;

pub use configuration_directory::configuration_directory;
pub use configuration_directory_from::configuration_directory_from;
pub use process_home::process_home;
