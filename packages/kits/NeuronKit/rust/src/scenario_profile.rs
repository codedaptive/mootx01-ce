//! ScenarioProfile. Preference signal carried alongside a
//! tournament outcome (NEURONKIT_INTERFACE `ScenarioProfile`).
//!
//! `tournament_report` is a runtime-only field: it is excluded from
//! JSON serialisation via `#[serde(skip)]`. The wire shape therefore
//! never contains the key.
//! The field is always `None` after deserialisation; callers that build
//! a ScenarioProfile from a live tournament populate it at construction
//! time (NEURONKIT_INTERFACE `ScenarioProfile`). The tournament winner
//! is advisory only (NEURONKIT_SPEC I-16).
//!
//! ScenarioProfile is a NeuronKit value type, not a LocusKit bitmap noun.
//! NeuronKit never executes SQL (NEURONKIT_SPEC B-1).
//!
//! JSON keys use the camelCase wire vocabulary: serde `rename_all` plus an
//! explicit "profileID" rename, since the catalog descriptors define Codable
//! camelCase as the wire vocabulary. Sorted-key encodings of the same field
//! values are pinned by the shared-artifact conformance gate
//! (scenario_profile section, canonicalJson).
//
// Over 150 lines: the inline tests, which stay in the module root so their test IDs hold.

mod partial_eq_for_scenario_profile;
mod scenario_profile_impl;

use crate::tournament_live::TournamentReport;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Scenario profile. `tournament_report` is a
/// runtime-only advisory field excluded from JSON (see module doc).
///
/// Custom `PartialEq` excludes `tournament_report`: the field is always
/// `None` after deserialisation (see `#[serde(skip)]`), so two profiles
/// that differ only in their advisory runtime report should compare equal
/// when checking logical identity.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScenarioProfile {
    /// The wire key is `profileID` (capital ID) — rename_all would
    /// emit `profileId`, so the key is pinned explicitly.
    #[serde(rename = "profileID")]
    pub profile_id: String,
    pub name: String,
    /// Interface `[String: Any]` narrowed to `[String: String]` for
    /// Codable round-trip. Callers serialise structured data as
    /// JSON-encoded strings.
    pub framing_parameters: BTreeMap<String, String>,
    /// Caller-supplied per-signal scoring breakdown. Keys are signal names;
    /// values are their numeric scores.
    pub scoring_breakdown: BTreeMap<String, f64>,
    pub preference_weights: BTreeMap<String, f64>,
    /// Caller-supplied ISO8601 instant; NeuronKit does not persist it.
    /// JSON serialization preserves the supplied string without reading a clock.
    pub created_at: String,
    pub training_eligible: bool,
    /// Tournament outcome attached at construction time. Runtime-only:
    /// excluded from JSON; `None` after deserialisation
    /// (NEURONKIT_INTERFACE `ScenarioProfile`). The winner is advisory
    /// only (NEURONKIT_SPEC I-16).
    #[serde(skip)]
    pub tournament_report: Option<TournamentReport>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_through_json_identically() {
        let mut framing: BTreeMap<String, String> = BTreeMap::new();
        framing.insert("focus".to_string(), "P0".to_string());
        framing.insert("horizon".to_string(), "1d".to_string());
        let mut scoring: BTreeMap<String, f64> = BTreeMap::new();
        scoring.insert("averageReward".to_string(), 0.42);
        scoring.insert("proposalAcceptanceRate".to_string(), 0.61);
        let mut weights: BTreeMap<String, f64> = BTreeMap::new();
        weights.insert("averageReward".to_string(), 0.5);
        weights.insert("proposalAcceptanceRate".to_string(), 0.5);

        let original = ScenarioProfile::new(
            "12345678-1234-1234-1234-123456789012".to_string(),
            "morning planning".to_string(),
            framing,
            scoring,
            weights,
            "2023-11-14T22:13:20Z".to_string(),
            true,
        );

        let data = serde_json::to_string(&original).unwrap();
        let decoded: ScenarioProfile = serde_json::from_str(&data).unwrap();
        assert_eq!(decoded, original);
    }

    #[test]
    fn tournament_report_runtime_only_not_in_json() {
        // `tournament_report` is `#[serde(skip)]` — it must never appear
        // in the JSON wire shape.
        let p = ScenarioProfile::new(
            "00000000-0000-0000-0000-000000000000".to_string(),
            "y".to_string(),
            BTreeMap::new(),
            BTreeMap::new(),
            BTreeMap::new(),
            "1970-01-01T00:00:00Z".to_string(),
            false,
        );
        let json = serde_json::to_string(&p).unwrap();
        assert!(!json.contains("tournament_report"), "serde(skip) must hide field: {json}");
        assert!(!json.contains("tournamentReport"), "camelCase variant absent: {json}");
        assert!(!json.contains("TournamentReport"), "type name absent: {json}");
    }

    #[test]
    fn tournament_report_field_present_in_memory() {
        use crate::tournament_live::TournamentReport;
        // The field is live — `with_report` populates it at creation time.
        let report = TournamentReport {
            winner: None,
            ranking: vec![],
            disqualified: vec![],
            evaluated_at: 0,
        };
        let p = ScenarioProfile::with_report(
            "00000000-0000-0000-0000-000000000000".to_string(),
            "z".to_string(),
            BTreeMap::new(),
            BTreeMap::new(),
            BTreeMap::new(),
            "1970-01-01T00:00:00Z".to_string(),
            false,
            report,
        );
        assert!(p.tournament_report.is_some(), "report must be populated");
        // JSON still omits it.
        let json = serde_json::to_string(&p).unwrap();
        assert!(!json.contains("tournament_report"), "serde(skip) must hide field: {json}");
    }

    // The wire keys are the camelCase vocabulary (with the
    // explicit profileID spelling) — never the Rust field names.
    #[test]
    fn wire_keys_are_swift_codable_camel_case() {
        let p = ScenarioProfile::new(
            "00000000-0000-0000-0000-000000000000".to_string(),
            "y".to_string(),
            BTreeMap::new(),
            BTreeMap::new(),
            BTreeMap::new(),
            "1970-01-01T00:00:00Z".to_string(),
            false,
        );
        let json = serde_json::to_string(&p).unwrap();
        for key in [
            "\"profileID\"",
            "\"framingParameters\"",
            "\"scoringBreakdown\"",
            "\"preferenceWeights\"",
            "\"createdAt\"",
            "\"trainingEligible\"",
        ] {
            assert!(json.contains(key), "missing wire key {key}: {json}");
        }
        assert!(!json.contains("profile_id"));
        assert!(!json.contains("created_at"));
    }
}
