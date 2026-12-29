//! The estate's declared preferences table (Bob R1): server preferences held
//! as rows in the estate database, plus the Jev judge's key and switch.
//!
//! ```text
//! estate_preferences(key TEXT PRIMARY KEY, value TEXT, keyID TEXT NULL, updated_at TEXT)
//! ```
//!
//! One row per [`EstatePreferenceRow`]; an absent row is unset.
//! `config.json` keeps only what a server needs to boot (device paths, daemon
//! cadence, compute placement); see GENIUSLOCUSKIT_SPEC "Estate preferences
//! table".
//!
//! Protection follows the estate's at-rest mode, never a table switch:
//! - full database (SQLCipher, every registered SQLite estate by default): the
//!   whole file is ciphertext, so every row is;
//! - row encryption (Mode 2): `value` is sealed per row under the estate key
//!   (PersistenceKit's protected-columns map lists `estate_preferences.value`;
//!   that is why the table declares `keyID`);
//! - plaintext (a transient estate, a registered one whose manifest declares
//!   plaintext, or a PostgreSQL estate without row encryption): rows are in
//!   the clear. This is the unencrypted mode benchmarking uses; it is chosen
//!   by the estate's posture (`EstateOpenPosture`), so an encrypted estate's
//!   table is never plaintext.
//!
//! The table has its own kit ID (`GeniusLocusKitPreferences`) and is not part
//! of the GLK composite schema: adding it needs no schema ladder hop. It is
//! created by provision, by `mootx01 upgrade` and by every write; a read of an
//! estate that has no table reads every row unset. It is never in a sync
//! manifest, so no row leaves the device through federation.
//!
//! Writes go through the plain row store. The recall and fact settings raise
//! no audit event. The two Jev rows are written only by `set_jev_judge`, which
//! appends one audit event per row written, in the same transaction (ruling
//! J3 B): it names the row and the action (`on`, `off`, `set`, `cleared`) and
//! never the value, so the key never reaches the audit log. The generic
//! setters refuse the Jev rows, so nothing else can write them unaudited.
//!
//! A key is stored only where the estate seals it (full database or row
//! encryption), unless the caller opts in (ruling J4 B): on a plaintext estate,
//! and on PostgreSQL without row encryption, `set_jev_judge` refuses a key
//! without `allow_plaintext_key` (the CLI's `--allow-plaintext-key`).
//!
//! Beside the closed rows, a keyed family: `fact_extraction.level.<kind>`, one
//! row per fact kind the user set, holding its quality level (95, 90, 85, 80 or
//! 75; an absent row is 90). `FactQualityLevelSetting` names the kinds and the
//! levels; `set_quality_level` is the only writer and refuses anything else.
//!
//! And the estate settings ([`EstateSettingKeys`]): the nine
//! `EstatePreferenceKey` switches, `fact_confidence_floor`, `modes_config` and
//! the preferred-worker families `feature_preference.<taskId>` and
//! `device_execution.<deviceId>.<taskId>`, each under the key its own setter
//! names. The readers read them here only; `mootx01 upgrade` carries an
//! estate's older manifest rows in once (`manifest_preference_fold`).
//!
use std::sync::Arc;

use persistence_kit::Storage;

mod estate_preference_row;
mod estate_setting_error;
mod estate_setting_keys;
mod fact_quality_level_error;
mod fact_quality_level_setting;
mod jev_judge_setting_error;
mod jev_judge_setting_state;
// The table's impl blocks, by what they do.
mod jev_judge;
mod quality_levels;
mod rows;
mod schema;
mod settings;
mod settings_import;
mod update_setting;

pub use estate_preference_row::EstatePreferenceRow;
pub use estate_setting_error::EstateSettingError;
pub use estate_setting_keys::EstateSettingKeys;
pub use fact_quality_level_error::FactQualityLevelError;
pub use fact_quality_level_setting::FactQualityLevelSetting;
pub use jev_judge_setting_error::JevJudgeSettingError;
pub use jev_judge_setting_state::JevJudgeSettingState;

/// The estate preferences table over one estate's storage.
#[derive(Clone)]
pub struct EstatePreferenceTable {
    storage: Arc<dyn Storage>,
    /// The estate the table's audit events name (event estate and row id).
    estate_id: uuid::Uuid,
}
