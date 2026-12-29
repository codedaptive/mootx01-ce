//! `EstateCoordinator::set_encode_speed`: Set the encode SPEED (drain QoS) for the estate's corpus
//! drain, mapping the `mode` arg of an import (`foreground` / `background`) onto the Corpus's
//! encode speed.

use super::*;

impl EstateCoordinator {
    /// Set the encode SPEED (drain QoS) for the estate's corpus drain, mapping
    /// the `mode` arg of an import (`foreground` / `background`) onto the Corpus's
    /// encode speed. No-op when no Corpus is registered (a bare estate has no
    /// encode drain). Affects embed fan-outs sized after this call.
    pub fn set_encode_speed(&self, handle: &EstateHandle, speed: EncodeSpeed) {
        if let Some(corpus) = self.corpus_kits.get(handle) {
            corpus.set_encode_speed(speed);
        }
    }
}
