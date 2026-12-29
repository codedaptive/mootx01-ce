use std::collections::HashMap;

use crate::EncoderModelSeed;

use super::cross_encoder_model_id::{CROSS_ENCODER_MODEL_ID, CROSS_ENCODER_TOKENIZER_HASH};

// ─────────────────────────────────────────────────────────────────────────────
// Known tokenizer hashes.
// sha256(vocab.txt) for each shipped model ID, sourced from
// tools/encoder-models/encoder-models-linux.json.
// Update when swapping the winner from the audition.
// ─────────────────────────────────────────────────────────────────────────────

/// sha256 of vocab.txt for each known bundled model ID.
/// The hash is identical between the Apple and Linux/Windows manifests
/// because both platforms ship the same source vocab file.
pub(super) fn known_tokenizer_hashes() -> HashMap<&'static str, &'static str> {
    let mut m = HashMap::new();
    m.insert(
        "minilm-l6-v2-w60",
        "07eced375cec144d27c900241f3e339478dec958f92fddbc551f295c992038a3",
    );
    m.insert(EncoderModelSeed::MODEL_ID, EncoderModelSeed::TOKENIZER_HASH);
    // The packaged cross encoder (ms-marco-MiniLM-L-6-v2 at revision
    // 233902d25c440f23af6f7d6e94d2946bac0bee0a) ships the same uncased BERT
    // vocabulary; its profile pins the same digest.
    m.insert(CROSS_ENCODER_MODEL_ID, CROSS_ENCODER_TOKENIZER_HASH);
    m
}
