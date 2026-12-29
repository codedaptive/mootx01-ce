use std::path::Path;

use crate::{cannot_write_message, WriteFailure};

/// Writes a bench report through `write`, which is called once with `out` and
/// `contents`. A failed write is exit 1, a runtime failure (the output cannot
/// be written), with the `cannot_write_message` diagnostic; exit 2 is kept for
/// usage errors. Benches pass `write_output_file`; tests pass their own writer
/// to control the outcome without a filesystem.
pub fn write_report(
    tool: &str,
    out: &Path,
    contents: &str,
    write: impl FnOnce(&Path, &str) -> std::io::Result<()>,
) -> Result<(), WriteFailure> {
    write(out, contents).map_err(|error| WriteFailure {
        exit_code: 1,
        message: cannot_write_message(tool, out, &error),
    })
}
