//! The body of `stage_temp`, with the close step injected.

/// The body of `stage_temp`, with the close injected so the tests can make the
/// close step itself report an error while the write, the fsync and the
/// handling of the close's result stay the production ones. `close` takes
/// ownership of `file` and always runs, after the write and the fsync whatever
/// they returned. The first error wins: a write or fsync error is returned over
/// the close's, and the close's error is returned only when the write and the
/// fsync succeeded.
pub fn stage_temp_with(
    mut file: std::fs::File,
    bytes: &[u8],
    close: impl FnOnce(std::fs::File) -> std::io::Result<()>,
) -> std::io::Result<()> {
    use std::io::Write as _;
    let written = file.write_all(bytes).and_then(|()| file.sync_all());
    let closed = close(file);
    written.and(closed)
}
