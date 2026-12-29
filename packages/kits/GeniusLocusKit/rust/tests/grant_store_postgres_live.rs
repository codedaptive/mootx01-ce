//! The Rust grant store on PostgreSQL, live (GENIUSLOCUSKIT_SPEC I-9 and
//! I-9a; PERSISTENCEKIT_SPEC I-3a).
//!
//! - A grant issued and revoked through `GrantStore` reads back revoked at the
//!   revocation instant and leaves the active list. The writer binds native
//!   timestamps, which the TIMESTAMPTZ columns accept.
//! - A `revoked_at` the reader cannot decode raises a storage error from `get`;
//!   it never reads as NULL, which would make the revoked grant live. The
//!   column is retyped to TEXT under the declared timestamp by a declared
//!   Custom migration hop, which the PostgreSQL ladder runs.
//!
//! Ignored by default; explicit runs require PERSISTENCEKIT_PG_URL to name
//! a live scratch PostgreSQL server.

use std::sync::Arc;

use genius_locus_kit::grants::grant_store::{GrantStore, GrantStoreError};
use genius_locus_kit::{CustodyMode, Grant, GrantLifetime, GrantScope, ReSharePermission};
use persistence_kit::schema::{Migration, SchemaDeclaration, SchemaOperation};
use persistence_kit::{BackendConfiguration, EstateConfiguration, PostgresStorage, Storage};
use uuid::Uuid;

fn url() -> String {
    std::env::var("PERSISTENCEKIT_PG_URL").ok().filter(|url| !url.is_empty())
        .expect("needs PERSISTENCEKIT_PG_URL naming a live scratch PostgreSQL server")
}

fn storage(url: &str) -> Arc<dyn Storage> {
    Arc::new(
        PostgresStorage::new(EstateConfiguration::new(
            Uuid::new_v4(),
            BackendConfiguration::Postgresql {
                connection_string: url.to_string(),
                pool_size: 1,
                connection_timeout_secs: 5.0,
                idle_timeout_secs: 30.0,
            },
        ))
        .expect("connect postgres"),
    )
}

fn grant() -> Grant {
    Grant {
        id: Uuid::new_v4(),
        grantee_estate_id: Uuid::new_v4(),
        scope: GrantScope::WholeEstate,
        content_level: 0,
        lifetime: GrantLifetime::Permanent,
        custody_mode: CustodyMode::Mediated,
        re_share_permission: ReSharePermission::None,
        inference_remaining_budget: 10.0,
        issued_at: 1_780_272_000.123, // 2026-06-01T00:00:00.123Z
        signature: vec![1, 2, 3],
    }
}

/// Issue, revoke and read back on PostgreSQL. The revocation instant keeps
/// its millisecond; the grant leaves the active list.
#[test]
#[ignore = "needs PERSISTENCEKIT_PG_URL naming a live scratch PostgreSQL server"]
fn grant_issue_revoke_read_back_on_postgres() {
    let url = url();
    let store = GrantStore::new(storage(&url)).expect("grant store on postgres");
    let g = grant();
    store.insert(&g).expect("issue");
    let issued = store.get(g.id).expect("get").expect("present");
    assert_eq!(issued.grant.issued_at, 1_780_272_000.123);
    assert_eq!(issued.revoked_at, None, "a fresh grant is live");
    assert_eq!(store.active_stored().expect("active").len(), 1);

    store.revoke_at_unix(g.id, 1_780_272_100.5).expect("revoke");
    let revoked = store.get(g.id).expect("get").expect("present");
    assert_eq!(revoked.revoked_at, Some(1_780_272_100.5), "revoked at the instant");
    assert!(store.active_stored().expect("active").is_empty(), "a revoked grant is not active");
    eprintln!(
        "grant_issue_revoke_read_back_on_postgres: issued_at {} revoked_at {:?}",
        revoked.grant.issued_at, revoked.revoked_at
    );
}

/// A revoked grant whose `revoked_at` no longer decodes is a storage error
/// from `get`, never a live grant.
#[test]
#[ignore = "needs PERSISTENCEKIT_PG_URL naming a live scratch PostgreSQL server"]
fn grant_unreadable_revoked_at_raises_on_postgres() {
    let url = url();
    let backing = storage(&url);
    let store = GrantStore::new(backing.clone()).expect("grant store on postgres");
    let g = grant();
    store.insert(&g).expect("issue");
    store.revoke_at_unix(g.id, 1_780_272_100.5).expect("revoke");

    // A second kit on the same estate declares the grants table unchanged and
    // one hop whose PostgreSQL statement retypes revoked_at to TEXT.
    let corrupting = SchemaDeclaration::new("GrantLiveCorruption", 1, vec![GrantStore::grants_table()])
        .with_migrations(vec![Migration {
            from_version: 0,
            to_version: 1,
            operations: vec![SchemaOperation::Custom {
                sqlite: None,
                postgresql: Some(
                    r#"ALTER TABLE "grants" ALTER COLUMN "revoked_at" TYPE TEXT USING "revoked_at"::text"#.into(),
                ),
            }],
        }]);
    backing.migrate(&corrupting).expect("the retyping hop runs");
    assert_eq!(backing.current_schema_version_for("GrantLiveCorruption").unwrap(), 1);

    match store.get(g.id) {
        Err(GrantStoreError::StorageFailure(text)) => {
            assert!(text.contains("corrupt stored value in") && text.contains("revoked_at"), "{text}");
            eprintln!("grant_unreadable_revoked_at_raises_on_postgres: {text}");
        }
        other => panic!("an unreadable revoked_at must raise, got {other:?}"),
    }
}
