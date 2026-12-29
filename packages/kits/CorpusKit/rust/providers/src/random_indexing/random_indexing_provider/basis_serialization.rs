use crate::basis_codec::{BasisCodecError, BasisReader, BasisWriter, BASIS_FORMAT_VERSION};
use crate::random_indexing::RI_BASIS_MAGIC;

use super::RandomIndexingProvider;

impl RandomIndexingProvider {
    // MARK: - Basis serialization

    /// Serialize the finalized RI basis to a versioned, little-endian blob.
    ///
    /// The RI basis is the `vocab` map (term → context vector) plus the
    /// pooling fit — the IDF table and the corpus-mean direction — so a
    /// reconstructed provider pools queries exactly as the trainer pooled
    /// documents. The model identity and projection seed are also captured
    /// so the reconstructed provider keys to the same Engram bucket. Byte
    /// layout, identical across ports:
    ///
    ///   model_id (string) | model_version (string) | projection_seed (u64)
    ///   | vocab (String→[f32] map, sorted keys)
    ///   | idf (String→f32 map, sorted keys) | mean_direction ([f32])
    pub fn serialize_basis(&self) -> Vec<u8> {
        let mut w = BasisWriter::new();
        w.write_magic(RI_BASIS_MAGIC);
        w.write_byte(BASIS_FORMAT_VERSION);
        w.write_string(&self.model_id);
        w.write_string(&self.model_version);
        w.write_u64(self.projection_seed);
        w.write_string_f32_vector_map(&self.vocab);
        w.write_string_f32_map(&self.idf_table);
        w.write_f32_array(&self.mean_direction);
        w.into_bytes()
    }

    /// Reconstruct a provider from a serialized RI basis blob.
    ///
    /// The reconstructed provider's `embed`/`embed_float` output is identical
    /// to the original finalized provider's (round-trip law). The training
    /// counts are not part of the basis, so a reconstructed provider is
    /// read-only for embedding. Returns `Err(BasisCodecError)` on a truncated
    /// blob, a format version other than `BASIS_FORMAT_VERSION`, or a magic
    /// mismatch — never panics.
    pub fn from_serialized_basis(bytes: &[u8]) -> Result<Self, BasisCodecError> {
        let mut r = BasisReader::new(bytes);
        r.expect_magic(RI_BASIS_MAGIC)?;
        r.expect_version(BASIS_FORMAT_VERSION)?;
        let model_id = r.read_string()?;
        let model_version = r.read_string()?;
        let projection_seed = r.read_u64()?;
        let vocab = r.read_string_f32_vector_map()?;
        let idf_table = r.read_string_f32_map()?;
        let mean_direction = r.read_f32_array()?;
        let mut provider = RandomIndexingProvider::with_parameters(
            model_id,
            model_version,
            projection_seed,
        );
        provider.validate_restored_vectors(vocab.values())?;
        if (!mean_direction.is_empty() && mean_direction.len() != provider.dimensions())
            || mean_direction.iter().any(|x| !x.is_finite())
            || idf_table.values().any(|x| !x.is_finite()) {
            return Err(BasisCodecError::Truncated("RI basis does not match declared numeric space".into()));
        }
        provider.vocab = vocab;
        provider.idf_table = idf_table;
        provider.mean_direction = mean_direction;
        provider.is_finalized = true;
        Ok(provider)
    }
}
