// codechi:test zit
//! Every migration-ranking function reproduces the shared vectors.

use cognition_kit::migration_ranking::{
    first_duplicate, lost_concepts, partition_origin, rank, PlanOutcome,
};

use super::support::{f32_of, fixture_path, hex32, CognitionVectors};

// ── The gate ─────────────────────────────────────────────────────────────────

#[test]
fn migration_ranking_reproduces_shared_vectors() {
    let data = std::fs::read_to_string(fixture_path()).expect("shared cognition_vectors.json");
    let v: CognitionVectors = serde_json::from_str(&data).expect("cognition vector schema");

    for c in &v.first_duplicate {
        let got = first_duplicate(&c.names);
        assert_eq!(got, c.expected, "first_duplicate {:?}", c.names);
    }

    for c in &v.lost_concepts {
        let got = lost_concepts(&c.dropped, &c.not_found);
        assert_eq!(got, c.expected, "lost_concepts");
    }

    for c in &v.partition_origin {
        let entries: Vec<(String, String)> = c
            .entries
            .iter()
            .map(|e| (e.id.clone(), e.content.clone()))
            .collect();
        let (migratable, dropped) = partition_origin(&entries);
        assert_eq!(migratable, c.expected_migratable, "partition migratable");
        assert_eq!(dropped, c.expected_dropped, "partition dropped");
    }

    for c in &v.migration_rank {
        let outcomes: Vec<PlanOutcome> = c
            .outcomes
            .iter()
            .map(|o| PlanOutcome {
                name: o.name.clone(),
                recall_overlap: f32_of(&o.recall_overlap),
                mean_reciprocal_rank: f32_of(&o.mean_reciprocal_rank),
                lost: o.lost.clone(),
            })
            .collect();
        let result = rank(&outcomes);

        assert_eq!(
            result.rankings.len(),
            c.expected_rankings.len(),
            "rank count"
        );
        for (got, want) in result.rankings.iter().zip(&c.expected_rankings) {
            assert_eq!(got.name, want.name, "ranked name");
            assert_eq!(
                hex32(got.recall_overlap),
                want.recall_overlap,
                "ranked recall_overlap"
            );
            assert_eq!(
                hex32(got.mean_reciprocal_rank),
                want.mean_reciprocal_rank,
                "ranked mrr"
            );
            assert_eq!(
                hex32(got.combined_score),
                want.combined_score,
                "ranked combined_score"
            );
        }

        assert_eq!(
            result.disqualified.len(),
            c.expected_disqualified.len(),
            "disqualified count"
        );
        for (got, want) in result.disqualified.iter().zip(&c.expected_disqualified) {
            assert_eq!(got.name, want.name, "disqualified name");
            assert_eq!(
                got.lost_concepts, want.lost_concepts,
                "disqualified lost_concepts"
            );
        }

        assert_eq!(result.winner, c.expected_winner, "winner");
    }
}
