// `control_socket_path`: the control socket path the Unix integration tests and the lib unit
// tests bind a host, a control channel or a `moot-mgr serve` child on. Included twice: by
// tests/common/mod.rs and, through `#[path]`, by src/lib.rs under `cfg(test)`.
// tests/integration/windows_control_tests.rs builds its own pipe path instead.

/// A control socket path unique to this call, for a host, a control channel or a
/// `moot-mgr serve` child.
///
/// On Unix the path is `/tmp/mm-<tag>-<12 hex digits>.sock`. A Unix socket path must fit in
/// `sun_path` (104 bytes on macOS, 108 on Linux), and a path under TMPDIR can pass that once
/// the file name is added, so the socket never goes under the temp directory. Keep `tag` short. Elsewhere
/// the path is the same file name under the temp directory: on Windows the control channel
/// turns it into a named pipe, where the length does not matter. `ControlChannel::stop`
/// unlinks the socket file, and `ResidentHost::stop` calls it.
pub fn control_socket_path(tag: &str) -> String {
    let name = format!("mm-{tag}-{}.sock", &uuid::Uuid::new_v4().simple().to_string()[..12]);
    #[cfg(unix)]
    {
        format!("/tmp/{name}")
    }
    #[cfg(not(unix))]
    {
        std::env::temp_dir().join(name).to_string_lossy().into_owned()
    }
}
