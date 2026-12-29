// STALE_TMP: the age past which a file left in tmp/ is swept at mount.

use std::time::Duration;

pub(super) const STALE_TMP: Duration = Duration::from_secs(5 * 60);
