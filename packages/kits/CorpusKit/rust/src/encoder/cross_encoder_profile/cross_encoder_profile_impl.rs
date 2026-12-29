// cross_encoder_profile_impl.rs: `impl CrossEncoderProfile`, the MiniLM revision pin, the artifact name and the one qualified profile.

use super::CrossEncoderProfile;

impl CrossEncoderProfile {
    /// Full source revision for the qualified MiniLM classifier. `model_version`
    /// carries the same revision; strict transcript recall
    /// validates and reports this complete pin.
    pub const MINILM_L6_REVISION: &'static str =
        "233902d25c440f23af6f7d6e94d2946bac0bee0a";

    /// Base name of the packaged model artifact: `<artifact_name>.aimodel`
    /// on Apple platforms; the Rust runtime reads the fixed HF file triple
    /// instead and does not use it. Derived from `model_id` so a second
    /// packaged profile never collides with the first. The packaging pipeline names the
    /// artifact by this rule.
    pub fn artifact_name(&self) -> String {
        // `ms-marco-minilm-l6-cross-v1` → `MsMarcoMinilmL6CrossV1`
        self.model_id
            .split('-')
            .map(|part| {
                let mut chars = part.chars();
                match chars.next() {
                    Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                    None => String::new(),
                }
            })
            .collect()
    }

    /// The one qualified profile: `cross-encoder/ms-marco-MiniLM-L-6-v2` at
    /// HF revision `233902d25c440f23af6f7d6e94d2946bac0bee0a`, FP32, pair
    /// limit 512 tokens, pool 50 / head 30 / spans 3, RRF k = 60. These are
    /// the values the lab measured; they are not tuned here.
    ///
    /// `tokenizer_hash` is `sha256(vocab.txt)` of that revision, which is
    /// the same 30 522-entry uncased BERT vocabulary the floor sentence
    /// encoder ships (`EncoderModelSpec::floor().tokenizer_hash`).
    pub fn minilm_l6() -> Self {
        Self {
            model_id: "ms-marco-minilm-l6-cross-v1".to_string(),
            model_version: "233902d25c440f23af6f7d6e94d2946bac0bee0a".to_string(),
            tokenizer_hash: "07eced375cec144d27c900241f3e339478dec958f92fddbc551f295c992038a3"
                .to_string(),
            max_sequence: 512,
            pool: 50,
            head: 30,
            spans: 3,
            rrf_k: 60,
        }
    }
}
