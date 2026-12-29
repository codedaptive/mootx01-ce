//! Install key custody: the backup record's publish and the staging close errors,
//! through the `test-seams` seams (ruling R-12; SPEC § 8.7).
//!
//! The cases here are the backup record write's rename route and its refusal
//! (F1 V1-V6), the staging close errors (C1-C3) and every temp name taken (A8). They
//! write real files in a scratch folder, so they are in the integration group. The
//! rest of the install-key custody tests are in src/install_key_tests/.
//!
//! Every test passes the backup as `InstallKeyBackup::Directory(<tempdir>)`: no test
//! touches the real `HOME` backup folder. Temp directories are unique per test (tag +
//! pid + counter) under `std::env::temp_dir()`.

mod staging_temp;
#[cfg(unix)]
mod rename_publish;
#[cfg(unix)]
mod rename_refusal;
