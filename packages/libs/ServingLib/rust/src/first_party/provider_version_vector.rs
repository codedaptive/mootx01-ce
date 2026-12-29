use std::collections::BTreeMap;

use super::canonical_encoder::CanonicalEncoder;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderVersionVector {
    pub provider_release_generation: u64,
    pub management_revision_minimum: u64,
    pub management_revision_maximum: u64,
    pub data_plane_revision_minimum: u64,
    pub data_plane_revision_maximum: u64,
    pub estate_schema_minimum: u64,
    pub estate_schema_maximum: u64,
    pub migration_target_schema: Option<u64>,
    pub capability_revisions: BTreeMap<String, u64>,
}

impl ProviderVersionVector {
    pub fn has_encodable_field_widths(&self) -> bool {
        u32::try_from(self.capability_revisions.len()).is_ok()
    }

    pub fn append_wire1_fields(&self, encoder: &mut CanonicalEncoder) {
        encoder.append_u64(self.provider_release_generation);
        encoder.append_u64(self.management_revision_minimum);
        encoder.append_u64(self.management_revision_maximum);
        encoder.append_u64(self.data_plane_revision_minimum);
        encoder.append_u64(self.data_plane_revision_maximum);
        encoder.append_u64(self.estate_schema_minimum);
        encoder.append_u64(self.estate_schema_maximum);
    }
}
