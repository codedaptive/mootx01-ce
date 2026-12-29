//! The compute unit each encoder lane asks for, and its read from the estate
//! settings `config.json`.

use std::path::Path;

use corpus_kit::encoder::PlacementUnit;

use super::bulk_compute_unit_key::BULK_COMPUTE_UNIT_KEY;
use super::compute_unit_key::COMPUTE_UNIT_KEY;
use super::encoder_lane::EncoderLane;
use super::section::SECTION;
use super::unit_named::unit_named;

/// The compute unit each encoder lane asks for (the estate's `encoder`
/// settings).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EncoderComputeUnits {
    /// The recall lane's unit.
    pub compute: PlacementUnit,
    /// The bulk lanes' unit.
    pub bulk: PlacementUnit,
}

impl EncoderComputeUnits {
    /// Both lanes on the Neural Engine: the setting's default.
    pub const DEFAULT: Self = Self { compute: PlacementUnit::NeuralEngine, bulk: PlacementUnit::NeuralEngine };
}

impl Default for EncoderComputeUnits {
    /// Both lanes on the Neural Engine: the setting's default.
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl EncoderComputeUnits {
    /// The unit `lane` asks for.
    pub fn unit_for(&self, lane: EncoderLane) -> PlacementUnit {
        match lane {
            EncoderLane::Recall => self.compute,
            EncoderLane::Bulk => self.bulk,
        }
    }

    /// Whether the bulk lanes use the recall lane's encoder: the two units
    /// match, so one program serves both.
    pub fn shares_one_encoder(&self) -> bool {
        self.compute == self.bulk
    }

    /// The units in `settings_dir/config.json`; the default when the file,
    /// the section or a key is missing.
    pub fn read(settings_dir: &Path) -> Result<Self, String> {
        match std::fs::read(settings_dir.join("config.json")) {
            Ok(bytes) => Self::parse(&bytes),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(_) => Err("encoder configuration is unreadable".into()),
        }
    }

    /// The units in the settings text `bytes` (a whole `config.json`).
    pub fn parse(bytes: &[u8]) -> Result<Self, String> {
        let object = || "encoder configuration must be an object".to_string();
        // Well formed and parsed before the repeat check, so text a parser would read differently, or not at all, is refused as such.
        if !fact_extraction_kit::json_is_well_formed(bytes) {
            return Err(object());
        }
        let root: serde_json::Value = serde_json::from_slice(bytes).map_err(|_| object())?;
        if fact_extraction_kit::json_has_duplicate_keys(bytes) {
            return Err("encoder configuration repeats a key".into());
        }
        let root = root.as_object().ok_or_else(object)?;
        let Some(section) = root.get(SECTION) else { return Ok(Self::default()) };
        let section = section.as_object().ok_or_else(object)?;
        let unit = |key: &str| -> Result<PlacementUnit, String> {
            match section.get(key) {
                None => Ok(PlacementUnit::NeuralEngine),
                Some(value) => value
                    .as_str()
                    .and_then(unit_named)
                    .ok_or_else(|| format!("encoder.{key} must be neural-engine, gpu or cpu")),
            }
        };
        Ok(Self { compute: unit(COMPUTE_UNIT_KEY)?, bulk: unit(BULK_COMPUTE_UNIT_KEY)? })
    }
}
