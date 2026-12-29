// codechi:test zit
use super::*;


#[test]
fn sqlite_kit_id_invalid_rename_preserves_ownership() {
    for bad in REFUSED_KIT_IDS {
        for (old, new) in [(OLD_KIT, bad), (bad, NEW_KIT)] {
            let storage = uncached_sqlite_storage!();
            storage.open(&base_v1(OLD_KIT)).expect("open OldKit v1");
            assert_rename_refused(&*storage, old, new);
            assert_eq!(
                storage.current_schema_version_for(OLD_KIT),
                Ok(1),
                "a refused rename {old:?} to {new:?} leaves OldKit's row"
            );
            crate::admitted::sqlite(&storage, &base_v2(OLD_KIT))
                .expect("OldKit still owns drawers after a refused rename");
            let payload = Uuid::new_v4();
            assert_eq!(
                payload_after_insert(&*storage, payload),
                Some(TypedValue::Uuid(payload)),
                "after a refused rename {old:?} to {new:?}, OldKit's migrate must replace drawers"
            );
        }
    }
}
