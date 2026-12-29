use std::fmt;

use super::AnchorNotInRecalledSetError;

impl fmt::Display for AnchorNotInRecalledSetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "AnchorNotInRecalledSetError: anchor drawer '{}' not in recalled set",
            self.anchor_id
        )
    }
}
