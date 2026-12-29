/// §12 `daemon.port` location — `<configuration>/daemon.port`, where the mootx01 daemon
/// writes the port it actually bound. moot-mgr reads this to reach the daemon
/// rather than guessing 4242 (the daemon hunts off 4242 with `--http auto`).
pub fn daemon_port_file_path() -> std::path::PathBuf {
    genius_locus_kit::EstateCatalog::configuration_directory().join("daemon.port")
}
