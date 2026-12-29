// codechi:test zit
use crate::common::error_text_vectors::load_error_text_vectors;
use corpus_kit::{CorpusKitError, RetrainingSkipReason};
use std::collections::BTreeSet;

#[test]
fn description_matches_shared_vectors() {
    for row in load_error_text_vectors() {
        let name = row["case"].as_str().unwrap();
        let message = || row["message"].as_str().unwrap().to_owned();
        let number = |key: &str| usize::try_from(row[key].as_u64().unwrap()).unwrap();
        let error = match name {
            "encodingFailure" => CorpusKitError::EncodingFailure(message()),
            "decodingFailure" => CorpusKitError::DecodingFailure(message()),
            "tokenizerUnavailable" => CorpusKitError::TokenizerUnavailable(message()),
            "modelUnavailable" => CorpusKitError::ModelUnavailable(message()),
            "embeddingFailed" => CorpusKitError::EmbeddingFailed(message()),
            "storeUnavailable" => CorpusKitError::StoreUnavailable(message()),
            "drainTimeout" => CorpusKitError::DrainTimeout {
                pending: number("pending"), in_flight: number("in_flight"),
            },
            "notTrainable" => CorpusKitError::NotTrainable(message()),
            "attachedModeViolation" => CorpusKitError::AttachedModeViolation(message()),
            "invalidConfiguration" => CorpusKitError::InvalidConfiguration(message()),
            "staleRevision" => CorpusKitError::StaleRevision(message()),
            "counterExhausted" => CorpusKitError::CounterExhausted,
            "ingestAccountingMaintenanceRequired" => CorpusKitError::IngestAccountingMaintenanceRequired,
            "retrainingSkipped" => CorpusKitError::RetrainingSkipped(match row["reason"].as_str().unwrap() {
                "documentLimit" => RetrainingSkipReason::DocumentLimit {
                    actual: number("actual"), limit: number("limit"),
                },
                "cancelled" => RetrainingSkipReason::Cancelled,
                "deadlineExceeded" => RetrainingSkipReason::DeadlineExceeded,
                other => panic!("unknown reason: {other}"),
            }),
            other => panic!("unknown case: {other}"),
        };
        assert_eq!(format!("{}", error), row["text"].as_str().unwrap(), "{row}");
    }
}

#[test]
fn migration_required_displays_both_versions_and_the_upgrade_command() {
    assert_eq!(
        CorpusKitError::MigrationRequired { stored: 3, required: 5 }.to_string(),
        "CorpusKit store is at schema version 3, below the required 5; run mootx01 upgrade"
    );
}

#[test]
fn shared_vector_coverage() {
    let rows = load_error_text_vectors();
    let cases: BTreeSet<_> = rows.iter().map(|row| row["case"].as_str().unwrap()).collect();
    assert_eq!(cases, BTreeSet::from([
        "encodingFailure", "decodingFailure", "tokenizerUnavailable", "modelUnavailable",
        "embeddingFailed", "storeUnavailable", "drainTimeout", "notTrainable",
        "attachedModeViolation", "invalidConfiguration", "staleRevision", "counterExhausted",
        "ingestAccountingMaintenanceRequired", "retrainingSkipped",
    ]));
    let reasons: BTreeSet<_> = rows.iter().filter_map(|row| row["reason"].as_str()).collect();
    assert_eq!(reasons, BTreeSet::from(["documentLimit", "cancelled", "deadlineExceeded"]));
}
