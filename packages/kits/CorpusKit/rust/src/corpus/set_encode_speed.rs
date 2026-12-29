// set_encode_speed.rs: `Corpus::set_encode_speed`, the setter for the ingest drain's encode speed.

use super::*;

impl Corpus {
    /// Set the drain's encode SPEED. Called by the import path mapping the `mode`
    /// arg of `moot_palace_import`; affects embed fan-outs sized after this call.
    pub fn set_encode_speed(&self, speed: EncodeSpeed) {
        if let Ok(mut guard) = self.encode_speed.lock() {
            *guard = speed;
        }
    }
}
