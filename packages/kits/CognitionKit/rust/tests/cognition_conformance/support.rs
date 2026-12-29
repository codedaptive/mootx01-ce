//! Setup for the migration-ranking conformance test: the fixture path, the float codecs and the vector schema.

use std::path::PathBuf;

use serde::Deserialize;

pub(super) fn fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../Tests/CognitionKitTests/Fixtures/cognition_vectors.json")
}

pub(super) fn f32_of(s: &str) -> f32 {
    f32::from_bits(u32::from_str_radix(&s[2..], 16).unwrap())
}
pub(super) fn hex32(v: f32) -> String {
    format!("{:#010x}", v.to_bits())
}

// ── Schema (mirrored from CognitionVectorConformanceTests.swift) ─────────────

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct CognitionVectors {
    pub(super) first_duplicate: Vec<FirstDuplicateCase>,
    pub(super) lost_concepts: Vec<LostConceptsCase>,
    pub(super) partition_origin: Vec<PartitionOriginCase>,
    pub(super) migration_rank: Vec<MigrationRankCase>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct FirstDuplicateCase {
    pub(super) names: Vec<String>,
    pub(super) expected: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct LostConceptsCase {
    pub(super) dropped: Vec<String>,
    pub(super) not_found: Vec<String>,
    pub(super) expected: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct PartitionOriginEntry {
    pub(super) id: String,
    pub(super) content: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct PartitionOriginCase {
    pub(super) entries: Vec<PartitionOriginEntry>,
    pub(super) expected_migratable: Vec<String>,
    pub(super) expected_dropped: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct OutcomeInput {
    pub(super) name: String,
    pub(super) recall_overlap: String,
    pub(super) mean_reciprocal_rank: String,
    pub(super) lost: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RankedPlanEntry {
    pub(super) name: String,
    pub(super) recall_overlap: String,
    pub(super) mean_reciprocal_rank: String,
    pub(super) combined_score: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct DisqualifiedEntry {
    pub(super) name: String,
    pub(super) lost_concepts: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct MigrationRankCase {
    pub(super) outcomes: Vec<OutcomeInput>,
    pub(super) expected_rankings: Vec<RankedPlanEntry>,
    pub(super) expected_disqualified: Vec<DisqualifiedEntry>,
    pub(super) expected_winner: Option<String>,
}
