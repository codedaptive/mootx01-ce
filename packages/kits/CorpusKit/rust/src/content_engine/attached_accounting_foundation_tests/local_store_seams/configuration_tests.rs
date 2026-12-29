// codechi:test rit
// configuration_tests.rs: configuration store seams.

use crate::error::CorpusKitResult;
use crate::provider_configuration_store::CorpusProviderConfigurationStore;
use persistence_kit::TypedValue;
use std::sync::Arc;
use super::fixtures::{in_caller_block, local_estate};
use super::test_constants::{CONFIG, LATER_MILLIS};

/// Configuration reads, writes and invalidation run through the caller's handle. The
/// uncommitted token is visible in the transaction, the stored instant is the caller's, and a
/// malformed token reads as `None` on the caller's rows and on the public path.
#[test]
fn configuration_read_write_invalidate_uses_caller_rows() {
    let (storage, tap) = local_estate(&[]);
    let config = CorpusProviderConfigurationStore::new(Arc::clone(&storage));
    let tokens = in_caller_block(&storage, &tap, |rows| -> CorpusKitResult<_> {
        let before = config.generation_token_from(rows)?;
        config.mark_current_into("gen-1", LATER_MILLIS, rows)?;
        let written = config.generation_token_from(rows)?;
        let raw = rows.query(CONFIG, None, &[], None, None).expect("raw read");
        assert_eq!(raw.len(), 1, "one singleton row");
        assert!(
            matches!(raw[0].get("singleton_id"), Some(TypedValue::Int(1))),
            "singleton identity is row 1"
        );
        assert!(
            matches!(
                raw[0].get("updated_at"),
                Some(TypedValue::Timestamp(millis)) if *millis == LATER_MILLIS
            ),
            "the caller's instant is stored as the row's update time"
        );
        tap.return_value(Some((CONFIG, "generation_token", TypedValue::Int(7))));
        let unreadable = config.generation_token_from(rows)?;
        tap.return_value(None);
        config.invalidate_into(rows)?;
        let cleared = config.generation_token_from(rows)?;
        config.mark_current_into("gen-2", LATER_MILLIS, rows)?;
        let remarked = config.generation_token_from(rows)?;
        Ok(vec![before, written, unreadable, cleared, remarked])
    })
    .expect("configuration block");
    assert_eq!(
        tokens,
        vec![None, Some("gen-1".to_string()), None, None, Some("gen-2".to_string())],
        "absent, written, malformed, invalidated, re-marked"
    );
    assert_eq!(
        config.generation_token(),
        Ok(Some("gen-2".to_string())),
        "the committed token is public"
    );
    tap.return_value(Some((CONFIG, "generation_token", TypedValue::Int(7))));
    assert_eq!(config.generation_token(), Ok(None), "a malformed token reads as none publicly");
    tap.return_value(None);
}
