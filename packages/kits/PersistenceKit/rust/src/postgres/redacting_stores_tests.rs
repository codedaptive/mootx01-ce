// codechi:test zut
use super::redacting_stores_stand_in::SecretFailingStore;
use super::*;

#[test]
fn redacting_stores_redact_every_error() {
    let forms = Arc::new(PostgresSecretForms::new("postgres://moot_user:s3cretPW@db.example:5432/estate"));
    let inner = Arc::new(SecretFailingStore {
        underlying: "open postgres://moot_user:s3cretPW@db.example:5432/estate refused password s3cretPW".into(),
    });
    let row = RedactingRowStore { inner: inner.clone(), forms: forms.clone() };
    let blob = RedactingBlobStore { inner: inner.clone(), forms: forms.clone() };
    let audit = RedactingAuditLog { inner: inner.clone(), forms: forms.clone() };
    let dataset = RedactingDatasetStore { inner, forms };
    let rows: [(&str, StorageResult<()>); 4] = [
        ("row", row.count("items", None).map(drop)),
        ("blob", blob.get("key").map(drop)),
        ("audit", audit.count().map(drop)),
        ("dataset", dataset.drop_dataset(Uuid::nil())),
    ];
    for (name, result) in rows {
        assert_eq!(
            result,
            Err(StorageError::BackendError { underlying: "open [REDACTED] refused password [REDACTED]".into() }),
            "{name}"
        );
    }
}
