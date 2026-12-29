// codechi:test rit
use super::super::*;
use crate::{
    content::CorpusContentStore, CorpusContentChange, CorpusContentConfiguration,
    CorpusDocumentStore, CorpusIndexUnitPolicy, CorpusOperatingMode, EmbeddingModelConfig,
};
use persistence_kit::Storage;

#[derive(Clone, Default)]
struct RetryCountsProvider {
    documents: u64,
}

impl synapsekit::EmbeddingProvider for RetryCountsProvider {
    fn model_id(&self) -> &str {
        "retry-counts-v1"
    }

    fn model_version(&self) -> &str {
        "1.0.0"
    }

    fn embed(&self, _text: &str) -> Result<engram_lib::Engram, synapsekit::SynapseKitError> {
        Ok(engram_lib::Engram::ZERO)
    }

    fn embed_float(&self, _text: &str) -> Result<Vec<f32>, synapsekit::SynapseKitError> {
        Ok(vec![1.0])
    }
}

impl crate::TrainableEmbeddingBasis for RetryCountsProvider {
    fn train_on_corpus(&mut self, texts: &[&str]) {
        self.documents += texts.len() as u64;
    }

    fn accumulate_training(&mut self, texts: &[&str]) {
        self.documents += texts.len() as u64;
    }

    fn finalize_training(&mut self) {}

    fn serialize_basis(&self) -> Vec<u8> {
        self.documents.to_le_bytes().to_vec()
    }

    fn reconstruct_basis(
        &self,
        basis: &[u8],
    ) -> Result<Box<dyn synapsekit::EmbeddingProvider>, CorpusKitError> {
        Ok(Box::new(Self::from_bytes(basis)?))
    }

    fn release_basis(&mut self) {}

    fn reconstruct_trainable_basis(
        &self,
        basis: &[u8],
    ) -> Result<Box<dyn crate::TrainableEmbeddingBasis>, CorpusKitError> {
        Ok(Box::new(Self::from_bytes(basis)?))
    }

    fn add_to_counts(&mut self, _text: &str) {
        self.documents += 1;
    }

    fn serialize_counts(&self) -> Vec<u8> {
        self.documents.to_le_bytes().to_vec()
    }

    fn restore_counts(&mut self, bytes: &[u8]) -> Result<(), CorpusKitError> {
        *self = Self::from_bytes(bytes)?;
        Ok(())
    }

    fn counts_vocabulary_size(&self) -> usize {
        self.documents as usize
    }
}

impl RetryCountsProvider {
    fn from_bytes(bytes: &[u8]) -> Result<Self, CorpusKitError> {
        let raw: [u8; 8] = bytes
            .try_into()
            .map_err(|_| CorpusKitError::DecodingFailure("retry-counts fixture".to_string()))?;
        Ok(Self {
            documents: u64::from_le_bytes(raw),
        })
    }
}

/// SPEC I-21; GENIUSLOCUSKIT_SPEC I-26; twin: releasedEstateQueueJobPrepareTakesNoLaneOneClaimOrRow
/// Without deferred writes, preparation registers claims and writes vectors before returning.
#[test]
fn released_estate_queue_job_prepare_takes_no_lane_one_claim_or_row() {
    use persistence_kit::{Column, StoragePredicate, TypedValue};
    use synapsekit::{VectorRepresentationClaims, VectorRepresentationKey};

    const NOW: i64 = 1_700_000_000_000;
    let storage: Arc<dyn Storage> =
        Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    crate::schema_profile::test_profile_store::migrate_standalone_profile(storage.as_ref(), false);
    let source = Arc::new(CorpusDocumentStore::new(Arc::clone(&storage)));
    source.put("harbour ferry and tide", "seed-a", NOW).unwrap();
    source.put("copper lantern and harbour", "seed-b", NOW).unwrap();
    let engine = CorpusContentEngine::open(
        Arc::clone(&storage),
        CorpusContentConfiguration::new(
            CorpusOperatingMode::Standalone,
            CorpusIndexUnitPolicy::WholeContent,
        ).unwrap(),
        Arc::clone(&source) as Arc<dyn crate::CorpusContentSource>,
        vec![EmbeddingModelConfig::RandomIndexing {
            provider: Box::new(RetryCountsProvider::default()),
        }],
    ).unwrap();
    engine.train_trainable_slots(NOW, false).unwrap();
    engine.index_content("seed-a", NOW).unwrap();
    engine.index_content("seed-b", NOW).unwrap();

    let claims = VectorRepresentationClaims::new(Arc::clone(&storage));
    let key = VectorRepresentationKey::new("retry-counts-v1", "1.0.0", 1);
    let lane_one = StoragePredicate::And(vec![
        StoragePredicate::Eq(Column::new("vectors", "model_id"), TypedValue::Text("retry-counts-v1".into())),
        StoragePredicate::Eq(Column::new("vectors", "vector_index"), TypedValue::Int(1)),
    ]);
    assert!(claims.claims(crate::CLAIMS_CONSUMER).unwrap().contains(&key));
    assert!(storage.row_store().count("vectors", Some(&lane_one)).unwrap() > 0);
    claims.release_claim(crate::CLAIMS_CONSUMER, &key).unwrap();
    storage.row_store().delete("vectors", &lane_one).unwrap();
    assert!(!claims.claims(crate::CLAIMS_CONSUMER).unwrap().contains(&key));
    assert_eq!(storage.row_store().count("vectors", Some(&lane_one)).unwrap(), 0);

    let record = source.put("harbour ferry and lantern", "queued-prepare", NOW + 1).unwrap();
    let job = ContentIndexJob::from_change(
        &CorpusContentChange::Upsert {
            id: record.id,
            revision: record.revision,
            digest: record.digest,
        },
        None,
    );
    engine.prepare_queue_job(&job, NOW + 1, false, None, None).unwrap();

    assert!(!claims.claims(crate::CLAIMS_CONSUMER).unwrap().contains(&key));
    assert_eq!(storage.row_store().count("vectors", Some(&lane_one)).unwrap(), 0);
    let indexed = StoragePredicate::And(vec![
        StoragePredicate::Eq(Column::new("vectors", "model_id"), TypedValue::Text("retry-counts-v1".into())),
        StoragePredicate::Eq(Column::new("vectors", "vector_index"), TypedValue::Int(0)),
        StoragePredicate::Eq(Column::new("vectors", "item_id"), TypedValue::Text("queued-prepare".into())),
    ]);
    assert_eq!(storage.row_store().count("vectors", Some(&indexed)).unwrap(), 1);
}

#[test]
fn failed_last_write_does_not_double_fold_counts_on_retry() {
    use crate::corpus_provider_counts_store::CorpusProviderCountsStore;
    use persistence_kit::{EstateConfiguration, Storage};

    let scratch = crate::test_scratch::ScratchDir::new("counts-retry");
    let path_string = scratch.file("estate.sqlite3");
    let storage: Arc<dyn Storage> = Arc::new(
        SqliteStorage::new(EstateConfiguration::new(
            uuid::Uuid::new_v4(),
            BackendConfiguration::Sqlite {
                path: path_string.clone(),
                busy_timeout_secs: 0.05,
            },
        ))
        .expect("open sqlite"),
    );
    crate::schema_profile::test_profile_store::migrate_standalone_profile(storage.as_ref(), false);
    let source = Arc::new(CorpusDocumentStore::new(Arc::clone(&storage)));
    source
        .put("initial training vocabulary", "drawer-anchor", 10)
        .expect("put anchor");
    let engine = CorpusContentEngine::open(
        Arc::clone(&storage),
        CorpusContentConfiguration::new(
            CorpusOperatingMode::Standalone,
            CorpusIndexUnitPolicy::WholeContent,
        )
        .expect("configuration"),
        Arc::clone(&source) as Arc<dyn crate::CorpusContentSource>,
        vec![EmbeddingModelConfig::RandomIndexing {
            provider: Box::new(RetryCountsProvider::default()),
        }],
    )
    .expect("engine");
    engine
        .train_trainable_slots(10, false)
        .expect("train anchor");

    let record = source
        .put("retry must fold this document once", "drawer-retry", 11)
        .expect("put retry record");
    let job = ContentIndexJob::from_change(
        &CorpusContentChange::Upsert {
            id: record.id,
            revision: record.revision,
            digest: record.digest,
        },
        Some("retry-cursor".to_string()),
    );
    let (first_checkpoints, first_counts) = engine
        .prepare_queue_job(&job, 11, false, None, None)
        .expect("prepare first attempt");
    let first_counts = vec![first_counts.expect("first counts update")];

    // Hold the SQLite writer lock across the last-write transaction. The
    // derived rows are already present, but neither counts nor checkpoints
    // can commit; the durable reference would therefore be retried.
    let blocker = persistence_kit::sqlite_open_v2(&path_string, rusqlite::OpenFlags::default())
        .expect("sqlite initialisation refused")
        .expect("open blocker");
    blocker
        .execute_batch("BEGIN EXCLUSIVE")
        .expect("hold writer lock");
    engine
        .commit_queue_batch(&first_checkpoints, &first_counts, 11)
        .expect_err("last-write must surface SQLITE_BUSY");
    blocker
        .execute_batch("ROLLBACK")
        .expect("release writer lock");

    let (retry_checkpoints, retry_counts) = engine
        .prepare_queue_job(&job, 12, false, None, None)
        .expect("prepare retry");
    let retry_counts = vec![retry_counts.expect("retry counts update")];
    engine
        .commit_queue_batch(&retry_checkpoints, &retry_counts, 12)
        .expect("commit retry");

    let persisted = CorpusProviderCountsStore::new(Arc::clone(&storage))
        .load("retry-counts-v1", "1.0.0")
        .expect("load counts")
        .expect("counts row");
    assert_eq!(
        persisted.document_count, 2,
        "the anchor columns advance transactionally; the base blob stays compact"
    );
    let references: Vec<_> = CorpusProviderCountsStore::new(Arc::clone(&storage))
        .references("retry-counts-v1", "1.0.0")
        .expect("load references")
        .into_iter()
        .filter(|reference| !reference.is_subsumed())
        .collect();
    assert_eq!(references.len(), 1, "retry must persist one exact delta");
    assert_eq!(engine.maintained_document_count(), 2);
    drop(engine);
    let reopened = CorpusContentEngine::open(
        Arc::clone(&storage),
        CorpusContentConfiguration::new(
            CorpusOperatingMode::Standalone,
            CorpusIndexUnitPolicy::WholeContent,
        )
        .expect("configuration"),
        Arc::clone(&source) as Arc<dyn crate::CorpusContentSource>,
        vec![EmbeddingModelConfig::RandomIndexing {
            provider: Box::new(RetryCountsProvider::default()),
        }],
    )
    .expect("reopen engine");
    assert_eq!(
        reopened.maintained_document_count(),
        2,
        "reopen must replay the durable reference exactly once"
    );
    reopened
        .train_trainable_slots(13, true)
        .expect("provider publication compacts reference deltas");
    let compacted_references = CorpusProviderCountsStore::new(Arc::clone(&storage))
        .references("retry-counts-v1", "1.0.0")
        .expect("load compacted references");
    assert!(
        compacted_references
            .iter()
            .all(|reference| reference.is_subsumed()),
        "published base must subsume every ordinary delta; only a pending-admission marker may remain"
    );
    let compacted = CorpusProviderCountsStore::new(Arc::clone(&storage))
        .load("retry-counts-v1", "1.0.0")
        .expect("load compacted counts")
        .expect("compacted counts row");
    assert_eq!(compacted.document_count, 2);
    assert_eq!(reopened.maintained_document_count(), 2);
    drop(reopened);
    drop(source);
    drop(storage);
}
