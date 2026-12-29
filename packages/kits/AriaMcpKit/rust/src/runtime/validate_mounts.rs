/// Whether the serve's posture admits `mount_count` mounts. Pure: it opens
/// nothing and reads no estate.
///
/// Refuses any mount on the stdio arm (`http_mode` false: stdio starts no
/// hosts at all) and any mount under the frozen posture (a host's workers
/// write, and a frozen serve never writes). No mounts are always admitted.
/// The refusal describes the whole serve, so `run_mounted_with` calls this before
/// any estate opens and an `Err` ends the process with status 1. A repeated
/// estate is not this check's concern: `run_mounted_with` skips a mount whose
/// directory or estate file is already served before it opens (R-301), and the
/// coordinator refuses a repeated estate UUID inside the open.
pub fn validate_mounts(mount_count: usize, http_mode: bool, frozen: bool) -> Result<(), String> {
    if mount_count == 0 {
        return Ok(());
    }
    if !http_mode {
        return Err(
            "mounted estates need the resident HTTP transport (MOOTX01_HTTP_PORT); a stdio serve runs no estate hosts"
                .to_owned(),
        );
    }
    if frozen {
        return Err(
            "mounted estates cannot be served under MOOTX01_FROZEN=1: each mount runs background workers, and a frozen serve never writes"
                .to_owned(),
        );
    }
    Ok(())
}
