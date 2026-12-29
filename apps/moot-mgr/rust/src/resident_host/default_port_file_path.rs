/// §12 `mgr.port` default location — `<configuration>/mgr.port`, the one a
/// production host maintains.
pub fn default_port_file_path() -> std::path::PathBuf {
    genius_locus_kit::EstateCatalog::configuration_directory().join("mgr.port")
}
