//! The qualification driver itself: migrate, reclaim and qualify recall on a recoverable clone.
//! Past 150 lines: `qualify_large_estate_migration` is one 165-line test, moved whole.

use std::sync::Arc;
use std::time::Instant;

use corpus_kit::{CorpusContentConfiguration, CorpusContentEngine, CorpusIndexUnitPolicy, CorpusOperatingMode};
use corpus_kit_providers::default_ensemble;
use genius_locus_kit::intake::LocusDrawerContentSource;
use genius_locus_kit::EstateCoordinator;
use genius_locus_kit_migrations::{SharedContentMigrationExt, SharedContentMigrationState};
use synapsekit::engine::metric::FloatMetric;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::Storage;

use super::probe::probe;
use super::support::{q, NOW};
use super::token_stream_fingerprint::token_stream_fingerprint;

#[test]
#[ignore = "P6 qualification driver — needs MOOT_SCF_QUAL_DB pointing at a recoverable clone"]
fn qualify_large_estate_migration() {
    let path = std::env::var("MOOT_SCF_QUAL_DB")
        .expect("needs MOOT_SCF_QUAL_DB pointing at a recoverable clone");
    let owner = std::env::var("MOOT_SCF_QUAL_OWNER").unwrap_or_else(|_| "mootx01-user".into());

    probe(&path, "before");

    let mut coord = EstateCoordinator::new();
    let t_open = Instant::now();
    let sqlite_store =
        SqliteDrawerStore::from_path(&path, NOW, None, 30.0).expect("SqliteDrawerStore::from_path");
    let store: Arc<dyn DrawerStore> = Arc::new(sqlite_store);
    let storage: Arc<dyn Storage> = store.storage().expect("sqlite store exposes storage");
    let handle = coord
        .open(store, OwnerCredentials::new(&owner), 0, 100)
        .expect("open estate");
    q(
        "open_secs",
        format!("{:.2}", t_open.elapsed().as_secs_f64()),
    );

    // Migration (idempotent + resumable — a rerun after a kill resumes from
    // the persisted state and cursor).
    let t_mig = Instant::now();
    let report = coord
        .run_shared_content_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW, default_ensemble())
        .expect("migration");
    q(
        "migration_secs",
        format!("{:.2}", t_mig.elapsed().as_secs_f64()),
    );
    q("migration.state", format!("{:?}", report.state));
    q("migration.legacy_chunk_count", report.legacy_chunk_count);
    q(
        "migration.legacy_vector_key_count",
        report.legacy_vector_key_count,
    );
    q(
        "migration.rebuilt_content_count",
        report.rebuilt_content_count,
    );
    q(
        "migration.estimated_reclaimable_bytes",
        report.estimated_reclaimable_bytes.unwrap_or(-1),
    );
    if report.rebuilt_content_count > 0 && t_mig.elapsed().as_secs_f64() > 0.0 {
        q(
            "migration.index_throughput_per_sec",
            format!(
                "{:.1}",
                report.rebuilt_content_count as f64 / t_mig.elapsed().as_secs_f64()
            ),
        );
    }
    assert!(matches!(
        report.state,
        SharedContentMigrationState::ReclaimPending | SharedContentMigrationState::Complete
    ));

    probe(&path, "migrated");

    // Physical reclamation (WAL checkpoint + VACUUM) through the completion
    // hook — skipped (idempotent no-op) if a prior run already completed.
    let t_rec = Instant::now();
    let maintenance = coord
        .complete_shared_content_reclaim(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW)
        .expect("reclaim");
    q(
        "reclaim_secs",
        format!("{:.2}", t_rec.elapsed().as_secs_f64()),
    );
    if let Some(m) = &maintenance {
        q("reclaim.performed", m.performed);
        q("reclaim.freelist_before", m.freelist_pages_before);
        q("reclaim.freelist_after", m.freelist_pages_after);
        q("reclaim.file_bytes_before", m.file_size_bytes_before);
        q("reclaim.file_bytes_after", m.file_size_bytes_after);
        q("reclaim.wal_bytes_before", m.wal_bytes_before);
        q("reclaim.wal_bytes_after", m.wal_bytes_after);
        q("reclaim.reclaimed_bytes", m.reclaimed_bytes);
    }
    let status = coord.shared_content_reclaim_status(&handle);
    q("status.state", format!("{:?}", status.state));
    q(
        "status.reclaimed_bytes",
        status.reclaimed_bytes.unwrap_or(-1),
    );

    probe(&path, "reclaimed");

    // Post-migration recall qualification: attached engine over the SAME
    // storage — BM25 hits must BE drawer IDs and hydrate directly.
    let estate = coord.estate_for(&handle).expect("estate").clone();
    let content_source = LocusDrawerContentSource::new(estate.clone());
    let engine = CorpusContentEngine::open(
        Arc::clone(&storage),
        CorpusContentConfiguration::new(
            CorpusOperatingMode::Attached,
            CorpusIndexUnitPolicy::WholeContent,
        )
        .expect("config"),
        Arc::new(LocusDrawerContentSource::new(estate.clone())),
        default_ensemble(),
    )
    .expect("engine");
    let (token_digest, token_count) =
        token_stream_fingerprint(&content_source).expect("token-stream fingerprint");
    q("recall.token_stream_fnv64", token_digest);
    q("recall.token_count", token_count);
    q(
        "recall.indexed_sources",
        engine.indexed_source_ids().map(|s| s.len()).unwrap_or(0),
    );
    q(
        "recall.coverage_attestations",
        engine
            .index_coverage_attestations()
            .map(|a| a.len())
            .unwrap_or(0),
    );
    // Per-provider coverage under the LIVE generations.
    for (model_id, digest) in engine.provider_generations() {
        q(
            &format!("recall.coverage.{model_id}"),
            engine.covered_count(&model_id).ok().flatten().unwrap_or(0),
        );
        q(&format!("recall.generation.{model_id}"), digest);
    }
    for (i, query) in [
        "project planning decisions",
        "release engineering process",
        "memory estate",
    ]
    .iter()
    .enumerate()
    {
        // Per-signal whole-record float lane (sidecar build only): every
        // configured signal must serve.
        {
            let t_f = Instant::now();
            let per_signal = engine.float_nearest_per_signal(query, 5, FloatMetric::Cosine);
            q(
                &format!("recall.q{i}.float_all_signals_ms"),
                format!("{:.1}", t_f.elapsed().as_secs_f64() * 1000.0),
            );
            for (model_id, outcome) in &per_signal {
                let served = matches!(outcome, corpus_kit::FloatLaneOutcome::Hits(h) if !h.is_empty());
                q(&format!("recall.q{i}.float.{model_id}.served"), served);
            }
        }
        let t_q = Instant::now();
        let hits = engine.bm25_top_k(query, 5).unwrap_or_default();
        q(
            &format!("recall.q{i}.latency_ms"),
            format!("{:.1}", t_q.elapsed().as_secs_f64() * 1000.0),
        );
        q(&format!("recall.q{i}.hits"), hits.len());
        if let Some((top_id, score)) = hits.first() {
            // Direct identity: the hit ID hydrates a Drawer with NO mapping.
            let hydrated = estate.drawer_by_id(top_id).ok().flatten().is_some();
            q(&format!("recall.q{i}.top_score"), format!("{score:.3}"));
            q(&format!("recall.q{i}.top_hydrates_directly"), hydrated);
        }
    }
}
