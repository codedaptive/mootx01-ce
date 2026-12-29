// provider_slot.rs: `ProviderSlot`, one held embedding provider.

use super::*;

/// One held embedding provider plus its fresh-basis blob and cached modelID.
///
/// The per-provider unit the N-provider corpus fans operations over. `handle`
/// sits behind its own `Mutex`, so a slot's reindex or first-ingest can swap in
/// a freshly-trained provider through `&self` without locking the other slots.
/// `fresh_basis_blob` is the empty (untrained) serialized basis of a trainable
/// slot; see its field doc. `model_id` is cached so `model_id()` can return
/// `&str` for the default slot without locking. For N=1 the corpus holds exactly
/// one slot and every fan-out loop runs once.
pub(crate) struct ProviderSlot {
    /// The serving provider, behind a `Mutex` so a per-slot retrain can swap in
    /// a freshly-trained provider through `&self`. A `ProviderHandle`, not a
    /// bare box, so the trainable capability survives (see `ProviderHandle`).
    pub(crate) handle: Mutex<ProviderHandle>,
    /// The serialized EMPTY (untrained) basis of a trainable provider, the
    /// from-scratch factory. `Some` for every trainable slot, whether built fresh
    /// or reopened from a persisted basis; `None` only for non-trainable slots.
    /// Each training pass reconstructs a fresh provider from this blob and trains
    /// from scratch (`train_on_corpus` is additive). Kept for reopened slots too,
    /// so a restarted corpus can retrain on `reindex`.
    pub(crate) fresh_basis_blob: Option<Vec<u8>>,
    /// The maintained-counts accumulator for a trainable slot, held separately from
    /// `handle` behind its own `Mutex` so it can be folded through `&self`. `None`
    /// for non-trainable slots. It must not be the serving provider: for LSA,
    /// growing the maintained vocabulary would desync the serving provider's
    /// basis-aligned vocab from its frozen factors.
    pub(crate) counts: Mutex<Option<CountsState>>,
    /// Cached provider modelID. Stable for the corpus's lifetime (training
    /// mutates the basis, not the identity). Lets the corpus key the float lane
    /// and basis rows without locking the handle Mutex.
    pub(crate) model_id: String,
    /// Basis-generation anchor for coverage rows:
    /// stateless slots derive it from the model version; trainable slots
    /// carry the SHA-256 of the persisted basis blob (empty while
    /// untrained). Swapped alongside the handle on retrain.
    pub(crate) basis_digest: Mutex<String>,
}
