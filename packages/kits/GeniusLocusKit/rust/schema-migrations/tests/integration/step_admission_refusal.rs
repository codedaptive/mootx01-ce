use std::sync::Arc;

use fact_extraction_kit::FactTemplateLibrary;
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit_migrations::{
    backfill_derivation_quality_ranks, converge_canonical_payloads, converge_recall_trace_times,
    normalize_derivation_outcome_spellings, rederive_retired_typed_fact_results,
    reproject_template_facts, CanonicalPayloadConvergenceError,
    DerivationOutcomeSpellingError, DerivationQualityRankBackfillError, RecallTimeConvergenceError,
    TemplateFactReprojectionError, TypedFactRederiveError,
};
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};

use crate::scratch::ScratchDir;

#[test]
fn step_entries_refuse_without_admission() {
    for entry in ["canonical", "quality", "spelling", "rederive", "recall", "template"] {
        let dir = ScratchDir::new("step-admission-refusal");
        let legacy = dir.join("legacy");
        std::fs::create_dir(&legacy).unwrap();
        let path = legacy.join("estate.sqlite");
        let wal = legacy.join("estate.sqlite-wal");
        let config = EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::Sqlite {
            path: path.to_string_lossy().into_owned(), busy_timeout_secs: 5.0,
        });
        let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(config).unwrap());
        EstateFormatStore::new(Arc::clone(&storage)).stamp(EstateFormatVersion::V1_18, 0).unwrap();
        let library = FactTemplateLibrary::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../FactExtractionKit/Tests/Conformance/template_projection_v2_templates"),
            "template-projection-v2".into()).unwrap();
        let before = (std::fs::read(&path).unwrap(), std::fs::read(&wal).unwrap());
        let message = match entry {
            "canonical" => {
                let error = converge_canonical_payloads(Arc::clone(&storage), None).unwrap_err();
                assert!(matches!(error, CanonicalPayloadConvergenceError::NotAdmitted(_)));
                error.to_string()
            }
            "quality" => {
                let error = backfill_derivation_quality_ranks(Arc::clone(&storage), None).unwrap_err();
                assert!(matches!(error, DerivationQualityRankBackfillError::NotAdmitted(_)));
                error.to_string()
            }
            "spelling" => {
                let error = normalize_derivation_outcome_spellings(Arc::clone(&storage), None).unwrap_err();
                assert!(matches!(error, DerivationOutcomeSpellingError::NotAdmitted(_)));
                error.to_string()
            }
            "rederive" => {
                let error = rederive_retired_typed_fact_results(Arc::clone(&storage), None).unwrap_err();
                assert!(matches!(error, TypedFactRederiveError::NotAdmitted(_)));
                error.to_string()
            }
            "recall" => {
                let error = converge_recall_trace_times(Arc::clone(&storage), None).unwrap_err();
                assert!(matches!(error, RecallTimeConvergenceError::NotAdmitted(_)));
                error.to_string()
            }
            "template" => {
                let error = reproject_template_facts(Arc::clone(&storage), None, &library).unwrap_err();
                assert!(matches!(error, TemplateFactReprojectionError::NotAdmitted(_)));
                error.to_string()
            }
            _ => unreachable!(),
        };
        assert_eq!(message, "schema upgrade refused: not admitted by the upgrader; run mootx01 upgrade", "{entry}");
        assert_eq!((std::fs::read(&path).unwrap(), std::fs::read(&wal).unwrap()), before, "{entry}");
    }
}
