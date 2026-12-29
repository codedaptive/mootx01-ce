// codechi:test zut
use super::*;

#[test]
fn read_error_kinds_never_include_error_payloads() {
    let marker = "private-stored-value-marker";
    for (error, kind) in [
        (StorageError::BackendUnavailable { reason: marker.into() }, "BackendUnavailable"),
        (StorageError::BackendError { underlying: marker.into() }, "BackendError"),
        (StorageError::CorruptStoredValue {
            table: marker.into(), column: marker.into(), stored_text: marker.into(),
        }, "CorruptStoredValue"),
        (StorageError::UndeclaredColumn { table: marker.into(), column: marker.into() }, "UndeclaredColumn"),
        (StorageError::NotAPersistenceKitStore { location: marker.into() }, "NotAPersistenceKitStore"),
    ] {
        assert_eq!(read_error_kind(&error), kind);
        assert!(!read_error_kind(&error).contains(marker), "a diagnostic must not disclose stored data");
    }
    let layout = read_error_kind(&StorageError::StorageLayoutRequiresMigration { stored_version: 4242, current_version: 9191 });
    assert_eq!(layout, "StorageLayoutRequiresMigration");
    assert!(!layout.contains("4242") && !layout.contains("9191"), "a diagnostic must not disclose stored data");
    let frozen = read_error_kind(&StorageError::FrozenSchemaRequiresMigration {
        kit_id: marker.into(), stored_version: 4343, declared_version: 9292,
    });
    assert_eq!(frozen, "FrozenSchemaRequiresMigration");
    assert!(
        !frozen.contains(marker) && !frozen.contains("4343") && !frozen.contains("9292"),
        "a diagnostic must not disclose stored data"
    );
}
