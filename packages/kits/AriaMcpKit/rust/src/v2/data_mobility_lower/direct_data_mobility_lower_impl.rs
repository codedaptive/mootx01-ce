//! `impl DirectDataMobilityLower`: the constructors and the selected estate.

use locus_kit::adjectives::AdjectiveSensitivity;
use uuid::Uuid;

use crate::estate_registry::{EstateRegistry, OpenEstate};
use crate::v2::data_mobility::V2DataMobilityAdmission;

use super::DirectDataMobilityLower;

impl<'a> DirectDataMobilityLower<'a> {
    pub const fn new(registry: &'a EstateRegistry) -> Self {
        Self { registry, maximum_sensitivity: AdjectiveSensitivity::Elevated, grant: None }
    }

    /// The lower under `live_grant` (its sensitivity and id): the ceiling is
    /// the grant's sensitivity, or elevated without one.
    pub fn with_live_grant(
        registry: &'a EstateRegistry,
        live_grant: Option<(AdjectiveSensitivity, Uuid)>,
    ) -> Self {
        Self {
            registry,
            maximum_sensitivity: live_grant.map_or(AdjectiveSensitivity::Elevated, |(sensitivity, _)| sensitivity),
            grant: live_grant.map(|(_, grant)| grant),
        }
    }

    pub(super) fn selected_open(&self, admission: &V2DataMobilityAdmission) -> Result<&OpenEstate, String> {
        let open = &self.registry.default;
        (open.estate_id == admission.estate_id).then_some(open)
            .ok_or_else(|| format!("admitted estate {} is not the selected estate", admission.estate_id))
    }
}
