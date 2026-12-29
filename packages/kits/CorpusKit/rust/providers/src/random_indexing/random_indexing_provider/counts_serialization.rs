use std::collections::HashMap;

use crate::basis_codec::{BasisCodecError, BasisReader, BasisWriter, BASIS_FORMAT_VERSION};
use crate::random_indexing::RI_COUNTS_MAGIC;
use crate::term_document_counts::TermDocumentCounts;

use super::RandomIndexingProvider;

impl RandomIndexingProvider {
    // MARK: - Counts serialization

    /// Emit the counts frame and fields shared by `serialize_counts` and
    /// `decompose_counts`: everything except which vocabulary map is inline.
    fn write_counts_header(&self, w: &mut BasisWriter, vocabulary: &HashMap<String, Vec<f32>>) {
        w.write_magic(RI_COUNTS_MAGIC);
        w.write_byte(BASIS_FORMAT_VERSION);
        w.write_string(&self.model_id);
        w.write_string(&self.model_version);
        w.write_u64(self.projection_seed);
        w.write_string_f32_vector_map(vocabulary);
        w.write_u32(self.counts.document_count() as u32);
        w.write_string_u32_map(&self.counts.document_frequencies());
    }

    /// Serialize the maintained state to a versioned counts blob.
    /// Byte-identical across ports:
    ///
    ///   model_id (string) | model_version (string) | projection_seed (u64)
    ///   | vocab (String→[f32] map, sorted keys)
    ///   | document_count (u32) | document_frequencies (String→u32 map, sorted keys)
    pub fn serialize_counts(&self) -> Vec<u8> {
        let mut w = BasisWriter::new();
        self.write_counts_header(&mut w, &self.vocab);
        w.into_bytes()
    }

    /// Split the counts blob into its fixed header and one entry per term.
    ///
    /// The header is `serialize_counts` with an EMPTY vocabulary map — so it
    /// stays a decodable RICT blob on its own and the `counts` column never
    /// becomes NULL or undecodable (a reader that ignores term rows still gets
    /// a valid, empty vocabulary plus the document count and df table).
    ///
    /// Each entry's vector is exactly the bytes `write_f32_array` emits for
    /// that term inside the blob: `u32 count` then `count` little-endian f32.
    /// Reusing the same writer is deliberate — the per-term encoding is the
    /// cross-port conformance contract and must not acquire a second encoder
    /// that could drift between ports.
    pub fn decompose_counts(&self) -> (Vec<u8>, Vec<(String, Vec<u8>)>) {
        let mut header = BasisWriter::new();
        self.write_counts_header(&mut header, &HashMap::new());

        let terms = self
            .vocab
            .iter()
            .map(|(term, vector)| {
                let mut w = BasisWriter::new();
                w.write_f32_array(vector);
                (term.clone(), w.into_bytes())
            })
            .collect();
        (header.into_bytes(), terms)
    }

    /// Read the counts frame and fields written by `write_counts_header`,
    /// returning the inline vocabulary map (empty for a decomposed header).
    /// Installs the restored document-frequency table into `counts` and
    /// clears the pooling fit (the caller finalizes).
    fn read_counts_header(
        &mut self,
        r: &mut BasisReader<'_>,
    ) -> Result<HashMap<String, Vec<f32>>, BasisCodecError> {
        r.expect_magic(RI_COUNTS_MAGIC)?;
        r.expect_version(BASIS_FORMAT_VERSION)?;
        let model_id = r.read_string()?;
        let model_version = r.read_string()?;
        let projection_seed = r.read_u64()?;
        self.validate_restored_identity(&model_id, &model_version, projection_seed)?;
        let vocabulary = r.read_string_f32_vector_map()?;
        self.validate_restored_vectors(vocabulary.values())?;
        let document_count = r.read_u32()? as usize;
        let document_frequencies = r.read_string_u32_map()?;
        self.counts = TermDocumentCounts::from_restored_document_frequencies(
            document_frequencies,
            document_count,
        );
        self.idf_table = HashMap::new();
        self.mean_direction = Vec::new();
        self.is_finalized = false;
        Ok(vocabulary)
    }

    /// Rehydrate from a header plus per-term entries — inverse of
    /// `decompose_counts`.
    ///
    /// The header is validated exactly as `restore_counts` validates a full
    /// blob, so a mismatched provider or format version still fails closed.
    /// Term order is irrelevant: the result is a map, and only the blob WRITER
    /// needs the UTF-8 byte ordering that keeps the two ports byte-identical.
    pub fn restore_counts_from_parts(
        &mut self,
        header: &[u8],
        terms: &[(String, Vec<u8>)],
    ) -> Result<(), BasisCodecError> {
        let mut r = BasisReader::new(header);
        let _ = self.read_counts_header(&mut r)?;

        let mut rebuilt = HashMap::with_capacity(terms.len());
        for (term, vector) in terms {
            let mut vr = BasisReader::new(vector);
            rebuilt.insert(term.clone(), vr.read_f32_array()?);
        }
        self.validate_restored_vectors(rebuilt.values())?;
        self.vocab = rebuilt;
        Ok(())
    }

    /// Restore the accumulated context vectors and document frequencies in
    /// place from a counts blob, so incremental maintenance resumes after a
    /// restart. Returns `Err(BasisCodecError)` on a bad blob — never panics.
    pub fn restore_counts(&mut self, bytes: &[u8]) -> Result<(), BasisCodecError> {
        let mut r = BasisReader::new(bytes);
        let vocabulary = self.read_counts_header(&mut r)?;
        self.vocab = vocabulary;
        Ok(())
    }
}
