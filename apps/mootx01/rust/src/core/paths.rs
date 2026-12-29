//! core/paths.rs — the port files in the configuration directory: the index
//! of `paths/`, one helper per file.
//!
//! The configuration directory is the estate catalog's
//! (`genius_locus_kit::EstateCatalog::configuration_directory()`, the one
//! place that spells it): `${XDG_DATA_HOME:-~/.local/share}/mootx01` on
//! Unix, `%LOCALAPPDATA%\com.mootx01.ce` on Windows. No environment value of
//! the product's own selects it; only the platform base-directory variables
//! are read. It holds the estate catalog (`estatecatalog.json`), the port
//! files (`daemon.port`, `mgr.port`) and, under `databases/`, the default
//! database location. Callers pass it to the helpers in `paths/`.
//!
//! Estate selection is the estate catalog's (`genius_locus_kit::EstateCatalog`):
//! `<default location>/<name>/estate.sqlite` for a bare name, the record's
//! directory otherwise. Nothing here names an estate.

mod daemon_port_file;
mod mgr_port_file;
mod read_port_file;
mod write_port_file;

pub use daemon_port_file::daemon_port_file;
pub use mgr_port_file::mgr_port_file;
pub use read_port_file::read_port_file;
pub use write_port_file::write_port_file;
