// compute_placement_display.rs: `impl fmt::Display for ComputePlacement`, the placement's load-line text.

use std::fmt;

use super::ComputePlacement;

impl fmt::Display for ComputePlacement {
    /// `neural-engine`, or `cpu (fallback: <reason>)`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.fallback_reason {
            Some(reason) => write!(f, "{} (fallback: {reason})", self.unit.as_str()),
            None => f.write_str(self.unit.as_str()),
        }
    }
}
