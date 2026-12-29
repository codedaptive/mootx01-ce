// estate_clocks.rs: `Corpus::estate_clocks`, the estate clocks accessor.

use super::*;

impl Corpus {
    pub(crate) fn estate_clocks(&self) -> &EstateClocks {
        &self.estate_clocks
    }
}
