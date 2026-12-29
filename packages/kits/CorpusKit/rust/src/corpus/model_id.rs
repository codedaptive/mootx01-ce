// model_id.rs: `Corpus::model_id`, the default provider's model id.

use super::*;

impl Corpus {
    /// Return the DEFAULT signal's model identifier.
    ///
    /// Used by the GLK vector lane to match stored vectors to the correct
    /// model so cross-model Hamming comparisons cannot occur. For an N-provider
    /// corpus this is the first held provider's model_id; the other signals'
    /// model_ids are reachable through `float_nearest_per_signal`.
    pub fn model_id(&self) -> &str {
        // Returns the default slot's cached identity (stable for the corpus
        // lifetime) so the signature stays `-> &str` without locking the handle
        // Mutex.
        &self.default_slot().model_id
    }
}
