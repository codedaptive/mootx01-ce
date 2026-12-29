//! `DoorManifest`: Optimizer-owned per-estate door-selection config stored under the estate
//! manifest key `"door_config"`.

// ---------------------------------------------------------------------------
// DoorManifest
// ---------------------------------------------------------------------------

/// Optimizer-owned per-estate door-selection config stored under the estate
/// manifest key `"door_config"`.
///
/// An absent or malformed manifest key falls back to `DoorManifest::default()`
/// (scoring = `MatrixAware`). An unknown
/// `scoring` string in the stored JSON also falls back to `MatrixAware` so a
/// bad provision degrades gracefully rather than breaking recall.
///
/// Wire format: `{"scoring":"rrf"}` — snake_case keys matching the
/// quality optimizer's emitted door-config format.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct DoorManifest {
    /// Scoring strategy to apply when no explicit `door` or `scoring`
    /// argument is supplied. Defaults to `MatrixAware` (the spec constant)
    /// when absent from the stored JSON.
    ///
    /// Custom serde helpers are required because `GLKRecallScoring` does not
    /// implement `serde::Serialize`/`Deserialize` — it only exposes a
    /// `raw_value()` string method. The serialize helper emits the rawValue
    /// string; the deserialize helper maps strings back to the enum, falling
    /// back to `MatrixAware` for unknown values.
    #[serde(
        default = "DoorManifest::default_scoring_str",
        rename = "scoring",
        serialize_with = "DoorManifest::serialize_scoring",
        deserialize_with = "DoorManifest::deserialize_scoring"
    )]
    pub scoring: crate::recall::GLKRecallScoring,
}

impl Default for DoorManifest {
    /// Spec-default: scoring = `MatrixAware`. An estate with no `"door_config"`
    /// manifest key resolves to this value.
    fn default() -> Self {
        Self { scoring: crate::recall::GLKRecallScoring::MatrixAware }
    }
}

impl DoorManifest {
    fn default_scoring_str() -> crate::recall::GLKRecallScoring {
        crate::recall::GLKRecallScoring::MatrixAware
    }

    /// Serialize `GLKRecallScoring` as its rawValue string so the manifest is
    /// human-readable and matches the quality-optimizer's emitted format.
    fn serialize_scoring<S>(
        scoring: &crate::recall::GLKRecallScoring,
        ser: S,
    ) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        ser.serialize_str(scoring.raw_value())
    }

    /// Deserialize a scoring rawValue string to `GLKRecallScoring`. Unknown
    /// values fall back to `MatrixAware` — a bad provision must degrade to
    /// the spec default rather than breaking recall. Mirrors the fail-quiet
    /// contract on `RecallTuningManifest` and `lane_weights`.
    fn deserialize_scoring<'de, D>(
        de: D,
    ) -> Result<crate::recall::GLKRecallScoring, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        // Use the fully-qualified path to avoid a bare `use serde::Deserialize`
        // import that would pollute the module-level namespace here.
        let s = <String as serde::Deserialize>::deserialize(de)?;
        Ok(match s.as_str() {
            "raw"            => crate::recall::GLKRecallScoring::Raw,
            "rrf"            => crate::recall::GLKRecallScoring::Rrf,
            "matrixAware"    => crate::recall::GLKRecallScoring::MatrixAware,
            "discriminative" => crate::recall::GLKRecallScoring::Discriminative,
            // Unknown scoring string: degrade to MatrixAware.
            _                => crate::recall::GLKRecallScoring::MatrixAware,
        })
    }
}
