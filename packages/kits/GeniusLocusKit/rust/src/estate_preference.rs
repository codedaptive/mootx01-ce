//! The generic estate-preference vocabulary: the USER-OWNED preferences a user
//! can configure per estate, each stored as a plain string in the estate
//! preferences table's setting row named by its key (`EstateSettingKeys`).
//! `EstateCoordinator::provision_preference` writes a preference;
//! `EstateCoordinator::provisioned_preference` reads it back.
//!
//! The five seeded switches other than `fact_extraction` are ON unless the row
//! holds `"off"`; `fact_extraction` and the two chest switches are OFF unless
//! it holds `"on"`. This inverts
//! the fail-quiet contract of the optimizer-provisioned manifest members
//! (`provision_door_config`, `provision_recall_tuning`, `provision_lane_weights`,
//! `provision_embedding_provider`) and of `provision_modes_config`, where absent
//! means `None` or the spec default. Here absent means the key's `default_value`:
//! `On` for the five seeded switches, `Off` for `fact_extraction` and the two
//! chest switches, `Nuextract` for `fact_extractor`. The seeding capsules write
//! `"on"` explicitly for the five switches and `"off"` for `fact_extraction`, so
//! a later default change cannot silently flip an estate already in use. A
//! stored value outside
//! `key.allowed_values()` also reads as `key.default_value()` — the same
//! fail-quiet contract `provisioned_door_config` applies to unrecognised JSON.

mod estate_preference_key;
mod estate_preference_value;
mod fact_confidence_floor_key;
mod fact_confidence_floor_text;

pub use estate_preference_key::EstatePreferenceKey;
pub use estate_preference_value::EstatePreferenceValue;
pub use fact_confidence_floor_key::FACT_CONFIDENCE_FLOOR_KEY;
pub use fact_confidence_floor_text::fact_confidence_floor_text;
