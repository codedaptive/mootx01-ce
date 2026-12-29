// fdc_semantic_ranker.rs
//
// Portable integer inference for the sparse FDC semantic-ranker artifact.
// Every feature, score, hierarchy threshold, and tie-break is integer-valued,
// so no platform ML runtime or floating-point inference is needed.
//
// FILE SIZE: over 150 lines only because of the inline tests.

mod aggregate;
mod binary_cursor_impl;
mod child_on_path;
mod expected_model_size;
mod fdc_semantic_candidate;
mod fdc_semantic_decision;
mod fdc_semantic_metadata;
mod fdc_semantic_ranker_impl;
mod features;
mod main_class;
mod ratio_at_least;
mod sha256_hex;

pub use fdc_semantic_candidate::FdcSemanticCandidate;
pub use fdc_semantic_decision::FdcSemanticDecision;
pub use fdc_semantic_metadata::FdcSemanticMetadata;

#[cfg(test)]
use features::features;
#[cfg(test)]
use sha256_hex::sha256_hex;

const MAGIC: &[u8] = b"FDCSMR1\0";
const FEATURE_SCHEMA: &str = "ascii-word-bigram-affix-fnv1a-v1";
const FNV_OFFSET: u64 = 14_695_981_039_346_656_037;
const FNV_PRIME: u64 = 1_099_511_628_211;
const MAXIMUM_TOKENS: usize = 256;
const MAXIMUM_FEATURES: usize = 1_024;
const AGGREGATE_CANDIDATE_LIMIT: usize = 5;
const MINIMUM_MATCHED_FEATURES: usize = 8;

const STOP_WORDS: &[&str] = &[
    "a", "about", "an", "and", "are", "as", "at", "be", "been", "by", "for", "from", "has", "have",
    "in", "into", "is", "it", "its", "of", "on", "or", "that", "the", "their", "this", "to", "was",
    "were", "with",
];

#[derive(Debug, Clone)]
pub struct FdcSemanticRanker {
    pub metadata: FdcSemanticMetadata,
    offsets: Vec<u32>,
    code_indices: Vec<u16>,
    weights: Vec<u8>,
}

#[derive(Debug)]
struct AggregateBucket {
    key: String,
    score: i64,
    count: usize,
}

struct BinaryCursor<'a> {
    data: &'a [u8],
    offset: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_tokens_collapse_to_the_same_features() {
        assert_eq!(
            features("mortgage lender credit", 16_384),
            features("mortgage mortgage lender credit", 16_384)
        );
    }

    #[test]
    fn non_ascii_bytes_are_token_boundaries() {
        assert_eq!(
            features("caf biology", 16_384),
            features("caf\u{e9} biology", 16_384)
        );
    }

    #[test]
    fn feature_extraction_caps_long_inputs() {
        let prefix = (0..300)
            .map(|index| format!("term{index}"))
            .collect::<Vec<_>>()
            .join(" ");
        assert_eq!(
            features(&prefix, 16_384),
            features(&format!("{prefix} ignoredtail"), 16_384)
        );
    }

    #[test]
    fn artifact_hash_mismatch_fails_closed() {
        const METADATA: &[u8] =
            include_bytes!("../../Sources/LatticeLib/Resources/FDCSemanticRanker.json");
        let mut model =
            include_bytes!("../../Sources/LatticeLib/Resources/FDCSemanticRanker.bin").to_vec();
        assert!(FdcSemanticRanker::from_artifacts(METADATA, &model).is_some());
        let last = model.len() - 1;
        model[last] ^= 1;
        assert!(FdcSemanticRanker::from_artifacts(METADATA, &model).is_none());
    }

    // The layout-rejection tests below twin the Swift FDCSemanticRankerTests vectors
    // (decodeModelReadsSyntheticLayout, decodeModelRejectsMalformedLayouts). Swift
    // checks the model layout in decodeModel; Rust checks it inside from_artifacts, after the
    // metadata gates. So each vector ships metadata whose model_sha256 is the hash of the
    // exact bytes under test: a rejection then comes from the layout check, not the hash gate.

    /// A model in the shipped layout. The defaults are the synthetic valid vector (2 features,
    /// 3 codes, 3 entries), so each rejection case changes one field.
    struct SyntheticModel {
        magic: Vec<u8>,
        feature_count: u32,
        code_count: u32,
        entry_count: u32,
        offsets: Vec<u32>,
        code_indices: Vec<u16>,
        weights: Vec<u8>,
    }

    impl SyntheticModel {
        fn new() -> Self {
            Self {
                magic: MAGIC.to_vec(),
                feature_count: 2,
                code_count: 3,
                entry_count: 3,
                offsets: vec![0, 1, 3],
                code_indices: vec![0, 2, 1],
                weights: vec![5, 1, 9],
            }
        }

        /// The model file bytes: magic, three u32 header counts, offsets, u16 code indices,
        /// u8 weights, all integers little-endian.
        fn bytes(&self) -> Vec<u8> {
            let mut out = self.magic.clone();
            out.extend_from_slice(&self.feature_count.to_le_bytes());
            out.extend_from_slice(&self.code_count.to_le_bytes());
            out.extend_from_slice(&self.entry_count.to_le_bytes());
            for offset in &self.offsets {
                out.extend_from_slice(&offset.to_le_bytes());
            }
            for index in &self.code_indices {
                out.extend_from_slice(&index.to_le_bytes());
            }
            out.extend_from_slice(&self.weights);
            out
        }
    }

    /// Metadata JSON that accepts a model of `feature_count` features, 3 codes and 3 entries
    /// whose bytes hash to `model`'s SHA-256.
    fn synthetic_metadata(feature_count: usize, model: &[u8]) -> Vec<u8> {
        format!(
            "{{\"version\":\"synthetic\",\"feature_schema\":\"{FEATURE_SCHEMA}\",\
             \"feature_count\":{feature_count},\"code_count\":3,\"entry_count\":3,\
             \"codes\":[\"000\",\"100\",\"200\"],\"norms\":[1,1,1],\
             \"model_sha256\":\"{}\"}}",
            sha256_hex(model)
        )
        .into_bytes()
    }

    /// True when the artifacts are rejected; the metadata expects `feature_count` features.
    fn is_rejected(model: &[u8], feature_count: usize) -> bool {
        FdcSemanticRanker::from_artifacts(&synthetic_metadata(feature_count, model), model)
            .is_none()
    }

    #[test]
    fn decode_model_reads_synthetic_layout() {
        let model = SyntheticModel::new();
        // The expected layout for the synthetic vector, written out byte by byte.
        let expected: Vec<u8> = vec![
            0x46, 0x44, 0x43, 0x53, 0x4D, 0x52, 0x31, 0x00, // "FDCSMR1\0"
            0x02, 0x00, 0x00, 0x00, // feature_count 2
            0x03, 0x00, 0x00, 0x00, // code_count 3
            0x03, 0x00, 0x00, 0x00, // entry_count 3
            0x00, 0x00, 0x00, 0x00, // offsets[0] = 0
            0x01, 0x00, 0x00, 0x00, // offsets[1] = 1
            0x03, 0x00, 0x00, 0x00, // offsets[2] = 3
            0x00, 0x00, // code_indices[0] = 0
            0x02, 0x00, // code_indices[1] = 2
            0x01, 0x00, // code_indices[2] = 1
            0x05, 0x01, 0x09, // weights 5, 1, 9
        ];
        assert_eq!(model.bytes(), expected);

        let bytes = model.bytes();
        let ranker = FdcSemanticRanker::from_artifacts(&synthetic_metadata(2, &bytes), &bytes)
            .expect("the synthetic valid model must decode");
        assert_eq!(ranker.offsets, vec![0, 1, 3]);
        assert_eq!(ranker.code_indices, vec![0, 2, 1]);
        assert_eq!(ranker.weights, vec![5, 1, 9]);
    }

    #[test]
    fn decode_model_rejects_malformed_layouts() {
        // The unmodified vector must decode, so each rejection below is caused by its one change.
        assert!(
            !is_rejected(&SyntheticModel::new().bytes(), 2),
            "baseline synthetic model must decode"
        );

        let mut flipped_magic = SyntheticModel::new();
        flipped_magic.magic[0] ^= 0x01;
        assert!(
            is_rejected(&flipped_magic.bytes(), 2),
            "magic byte 0 flipped"
        );

        // The three header-count cases keep the baseline byte length, so the size gate passes
        // and the header-versus-metadata comparison is what rejects.
        let mut feature_header = SyntheticModel::new();
        feature_header.feature_count = 3;
        assert!(
            is_rejected(&feature_header.bytes(), 2),
            "header feature_count 3 != metadata 2"
        );

        let mut code_header = SyntheticModel::new();
        code_header.code_count = 4;
        assert!(
            is_rejected(&code_header.bytes(), 2),
            "header code_count 4 != metadata 3"
        );

        let mut entry_header = SyntheticModel::new();
        entry_header.entry_count = 4;
        assert!(
            is_rejected(&entry_header.bytes(), 2),
            "header entry_count 4 != metadata 3"
        );

        let mut first_offset = SyntheticModel::new();
        first_offset.offsets = vec![1, 1, 3];
        assert!(is_rejected(&first_offset.bytes(), 2), "offsets[0] = 1");

        let mut last_offset = SyntheticModel::new();
        last_offset.offsets = vec![0, 1, 2];
        assert!(
            is_rejected(&last_offset.bytes(), 2),
            "offsets.last = 2 != entry_count 3"
        );

        // Four features, because Rust requires a power-of-two feature count (Swift's twin uses
        // three). Every offset stays at or below entry_count, so the decrease is the only fault.
        let mut decreasing = SyntheticModel::new();
        decreasing.feature_count = 4;
        decreasing.offsets = vec![0, 2, 1, 3, 3];
        assert!(
            is_rejected(&decreasing.bytes(), 4),
            "offsets decrease 2 -> 1"
        );

        let mut code_index = SyntheticModel::new();
        code_index.code_indices = vec![0, 3, 1];
        assert!(
            is_rejected(&code_index.bytes(), 2),
            "code index 3 == code_count 3"
        );

        let mut zero_weight = SyntheticModel::new();
        zero_weight.weights = vec![5, 0, 9];
        assert!(is_rejected(&zero_weight.bytes(), 2), "weight 0");

        // Short, trailing and empty models fail the expected_model_size gate before any layout
        // field is read; the metadata hash is recomputed for each, so the size gate is the cause.
        let valid = SyntheticModel::new().bytes();
        assert!(is_rejected(&valid[..valid.len() - 1], 2), "one byte short");
        let mut trailing = valid.clone();
        trailing.push(0x00);
        assert!(is_rejected(&trailing, 2), "one trailing byte");
        assert!(is_rejected(&[], 2), "empty data");
    }
}
