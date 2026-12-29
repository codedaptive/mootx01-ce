use substrate_kernel::float_vec_ops;

use crate::basis_codec::{BasisCodecError, BasisReader, BasisWriter, BASIS_FORMAT_VERSION};
use crate::lsa::{LSA_BASIS_MAGIC, LSA_COUNTS_MAGIC};
use crate::reduced_vocab::DEFAULT_REDUCED_VOCAB_CAP;
use crate::term_document_counts::TermDocumentCounts;

use super::LsaProvider;

impl LsaProvider {
    // MARK: Basis serialization

    /// Serialize the maintained trigger anchors (vocabulary + document count) to
    /// a versioned blob, byte-identical across ports (UTF-8-byte-sorted vocab map,
    /// fixed field order). The SVD basis and the
    /// per-document TF rows are NOT persisted here — the TF matrix is re-tokenized
    /// at refactor (re-tokenize-at-refactor decision).
    ///
    /// Blob layout (after MAGIC + version):
    ///   model_id (string) | model_version (string) | projection_seed (u64)
    ///   | document_count (u32) | vocab (String→u32 map, byte-sorted keys)
    pub fn serialize_counts(&self) -> Vec<u8> {
        let mut w = BasisWriter::new();
        w.write_magic(LSA_COUNTS_MAGIC);
        w.write_byte(BASIS_FORMAT_VERSION);
        w.write_string(&self.model_id);
        w.write_string(&self.model_version);
        w.write_u64(self.projection_seed);
        w.write_u32(self.counts.document_count() as u32);
        w.write_string_u32_map(&self.counts.vocab);
        w.into_bytes()
    }

    /// Restore the maintained vocabulary + document count from a counts blob into
    /// this provider, so incremental maintenance resumes across a restart. Does
    /// not touch the SVD basis. Returns `Err(BasisCodecError)` on a truncated,
    /// unknown-version, or magic-mismatched blob — never panics.
    pub fn restore_counts(&mut self, bytes: &[u8]) -> Result<(), BasisCodecError> {
        let mut r = BasisReader::new(bytes);
        r.expect_magic(LSA_COUNTS_MAGIC)?;
        r.expect_version(BASIS_FORMAT_VERSION)?;
        let _model_id = r.read_string()?;
        let _model_version = r.read_string()?;
        let _projection_seed = r.read_u64()?;
        let document_count = r.read_u32()? as usize;
        let vocab = r.read_string_u32_map()?;
        self.counts = TermDocumentCounts::from_restored(vocab, document_count);
        Ok(())
    }

    pub fn serialize_basis(&self) -> Vec<u8> {
        let mut w = BasisWriter::new();
        w.write_magic(LSA_BASIS_MAGIC);
        w.write_byte(BASIS_FORMAT_VERSION);
        w.write_string(&self.model_id);
        w.write_string(&self.model_version);
        w.write_u32(self.rank as u32);
        w.write_u32(self.svd_sweeps as u32);
        w.write_u64(self.projection_seed);
        w.write_u32(self.counts.document_count() as u32);
        w.write_u32(self.effective_rank as u32);
        // persist the REDUCED basis vocab; projection keys on it. The
        // full counts vocab is persisted by serialize_counts as the drift anchor.
        w.write_string_u32_map(&self.basis_vocab);
        w.write_f32_array(&self.idf_weights);
        w.write_f32_matrix(&self.u);
        w.write_f32_array(&self.sigma);
        w.write_f32_matrix(&self.vt);
        w.into_bytes()
    }

    /// Reconstruct a provider from a serialized LSA basis blob.
    ///
    /// The reconstructed provider's `embed`/`embed_float`/`document_embedding`
    /// output is identical to the original finalized provider's. Returns
    /// `Err(BasisCodecError)` on a truncated blob, an unknown format version,
    /// or a magic mismatch — never panics.
    pub fn from_serialized_basis(bytes: &[u8]) -> Result<Self, BasisCodecError> {
        let mut r = BasisReader::new(bytes);
        r.expect_magic(LSA_BASIS_MAGIC)?;
        r.expect_version(BASIS_FORMAT_VERSION)?;
        let model_id = r.read_string()?;
        let model_version = r.read_string()?;
        let rank = r.read_u32()? as usize;
        let svd_sweeps = r.read_u32()? as usize;
        let projection_seed = r.read_u64()?;
        let document_count = r.read_u32()? as usize;
        let effective_rank = r.read_u32()? as usize;
        let vocab = r.read_string_u32_map()?;
        let idf_weights = r.read_f32_array()?;
        let u = r.read_f32_matrix()?;
        let sigma = r.read_f32_array()?;
        let vt = r.read_f32_matrix()?;

        // Derive the pre-normalised document embeddings from U·Σ, matching
        // `finalize()`. An empty SVD section (never-finalized source) yields
        // empty doc_vecs and an empty `u`/`vt`, so `is_finalized()` stays false.
        let doc_vecs: Vec<Vec<f32>> = (0..u.len())
            .map(|d| {
                let v: Vec<f32> = (0..effective_rank).map(|rr| u[d][rr] * sigma[rr]).collect();
                float_vec_ops::l2_normalize(v)
            })
            .collect();

        Ok(LsaProvider {
            model_id,
            model_version,
            rank: rank.max(1),
            svd_sweeps,
            projection_seed,
            counts: TermDocumentCounts::from_restored(vocab.clone(), document_count),
            idf_weights,
            u,
            vt,
            sigma,
            doc_vecs,
            effective_rank,
            reduced_vocab_cap: DEFAULT_REDUCED_VOCAB_CAP,
            basis_vocab: vocab,
        })
    }
}
