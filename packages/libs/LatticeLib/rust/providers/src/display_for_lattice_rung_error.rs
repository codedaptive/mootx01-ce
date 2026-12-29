use std::fmt;

use crate::lattice_rung_error::LatticeRungError;

impl fmt::Display for LatticeRungError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}
