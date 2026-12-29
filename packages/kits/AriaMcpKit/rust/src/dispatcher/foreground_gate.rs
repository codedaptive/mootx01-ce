use genius_locus_kit::ForegroundGate;

use super::Dispatcher;

impl Dispatcher {
    pub fn foreground_gate(&self) -> &ForegroundGate {
        &self.foreground_gate
    }
}
