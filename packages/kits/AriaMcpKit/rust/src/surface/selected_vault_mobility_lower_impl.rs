//! `SelectedVaultMobilityLower`'s inherent impl: the direct lower call's arguments.

use super::*;

impl SelectedVaultMobilityLower<'_> {
    pub(super) fn direct_args(
        admission: &crate::v2::data_mobility::V2DataMobilityAdmission,
    ) -> BTreeMap<String, JsonValue> {
        BTreeMap::from([(
            "estateID".to_owned(),
            JsonValue::String(admission.estate_id.hyphenated().to_string()),
        )])
    }
}
