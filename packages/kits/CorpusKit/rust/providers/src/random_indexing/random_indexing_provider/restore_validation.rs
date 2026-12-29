use crate::basis_codec::BasisCodecError;

use super::RandomIndexingProvider;

impl RandomIndexingProvider {
    // MARK: - Private helpers

    pub(super) fn validate_restored_identity(&self, model_id: &str, model_version: &str, seed: u64)
        -> Result<(), BasisCodecError> {
        let alternate = |id: &str| synapsekit::RIRepresentation::for_model_id(id)
            .is_some_and(|profile| profile.kind() == synapsekit::VectorKind::Int8);
        if (alternate(&self.model_id) || alternate(model_id))
            && (model_id != self.model_id || model_version != self.model_version || seed != self.projection_seed) {
            return Err(BasisCodecError::MagicMismatch("RI representation identity mismatch".into()));
        }
        Ok(())
    }

    pub(super) fn validate_restored_vectors<'a>(&self, vectors: impl Iterator<Item = &'a Vec<f32>>)
        -> Result<(), BasisCodecError> {
        if vectors.into_iter().any(|vector| vector.len() != self.dimensions()
            || vector.iter().any(|x| !x.is_finite())) {
            return Err(BasisCodecError::Truncated("RI vector does not match declared dimension".into()));
        }
        Ok(())
    }
}
