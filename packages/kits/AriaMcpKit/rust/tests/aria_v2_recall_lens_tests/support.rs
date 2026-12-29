//! Setup shared by the recall and lens tests: the fixture ids, the argument
//! builder and the settings-default expansion limits.

use std::collections::BTreeMap;

use serving_lib::JsonValue;
use context_distill_lib::complete_content::ReferenceExpansionLimits;
use moot_product_identity::settings::ProductSettings;
use uuid::Uuid;

pub(super) const ESTATE: &str = "11111111-1111-4111-8111-111111111111";
pub(super) const MEMORY: &str = "22222222-2222-4222-8222-222222222222";

pub(super) fn uuid(value: &str) -> Uuid {
    Uuid::parse_str(value).unwrap()
}
pub(super) fn arguments(entries: impl IntoIterator<Item = (&'static str, JsonValue)>) -> JsonValue {
    JsonValue::Object(
        entries
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect::<BTreeMap<_, _>>(),
    )
}

/// Expansion bounds built from the product settings defaults. No host override
/// is in play and no configuration file is read.
pub(super) fn settings_limits() -> ReferenceExpansionLimits {
    ReferenceExpansionLimits::from_settings(&ProductSettings::default())
}
