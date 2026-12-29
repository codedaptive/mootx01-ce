// codechi:test rit
//! Refusals at the storage behind the session rows: past as-of reads are gated,
//! and claims and storage identity are checked.

use super::*;

/// The as-of defaults delegate None and Present to gated reads; a past HLC returns
/// FeatureGated without I/O or entering the session gate, even after close or from another
/// thread. A past-HLC read therefore does not poison the boundary.
#[test]
fn as_of_read_on_session_rows() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        let mut inside = Vec::new();
        let escaped = boundary(&rig.store, |rows| {
            inside.extend(as_of_reads(rows, None).into_iter().map(|(name, r)| (name, "none", r)));
            inside.extend(as_of_reads(rows, Some(AsOfCoordinate::Present)).into_iter().map(|(name, r)| (name, "present", r)));
            inside.extend(as_of_reads(rows, past()).into_iter().map(|(name, r)| (name, "past", r)));
            Ok(rows.clone())
        })
        .expect("as-of reads do not poison the session");
        for (name, at, result) in inside {
            let expected = if at == "past" {
                Err(StorageError::FeatureGated { feature: "asOfQuery".to_string() })
            } else {
                Ok(())
            };
            assert_eq!(result, expected, "{}", rig.case(&format!("{name} at {at}")));
        }
        let before = rig.tap.io_on(me());
        for at in [None, Some(AsOfCoordinate::Present)] {
            for (name, result) in as_of_reads(&escaped, at) {
                assert!(
                    matches!(result, Err(StorageError::TransactionEnded { .. })),
                    "{}: closed {name} at {at:?}: {result:?}",
                    rig.case("")
                );
            }
        }
        for (name, result) in as_of_reads(&escaped, past()) {
            assert_eq!(
                result,
                Err(StorageError::FeatureGated { feature: "asOfQuery".to_string() }),
                "{}: closed {name} at past",
                rig.case("")
            );
        }
        assert_eq!(rig.tap.io_on(me()), before, "{}", rig.case("closed as-of reads reach no row"));
        let mut foreign = None;
        let outcome = boundary(&rig.store, |rows| {
            foreign = Some(std::thread::scope(|scope| {
                scope.spawn(|| (me(), as_of_reads(rows, past()))).join().expect("thread")
            }));
            Ok(())
        });
        let (thread, reads) = foreign.expect("foreign thread ran");
        for (name, result) in reads {
            assert_eq!(
                result,
                Err(StorageError::FeatureGated { feature: "asOfQuery".to_string() }),
                "{}: foreign {name} at past",
                rig.case("")
            );
        }
        assert_eq!(rig.tap.io_on(thread), 0, "{}", rig.case("foreign as-of reads reach no row"));
        assert_eq!(outcome, Ok(()), "{}", rig.case("foreign past reads do not poison"));
    }
}

/// A claims ledger on another storage cannot write into this store's session: register and
/// release into refuse with InvalidPayload and no I/O. A ledger on the same storage can.
#[test]
fn claims_into_refuses_foreign_storage() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        let other = Rig::new(backend);
        boundary(&rig.store, |rows| rig.claims.register_claim_into(CONSUMER, &claim_key(), NOW_MS, rows))
            .expect("same-storage claim commits");
        assert_eq!(rig.claims.claimants(&claim_key()), Ok(vec![CONSUMER.to_string()]), "{}", rig.case("claim"));
        let mut foreign = Vec::new();
        let there = other.tap.io_on(me());
        let outcome = boundary(&rig.store, |rows| {
            foreign.push(other.claims.register_claim_into("glk-encode", &claim_key(), NOW_MS, rows));
            foreign.push(other.claims.release_claim_into(CONSUMER, &claim_key(), rows));
            Ok(())
        });
        for result in &foreign {
            assert_invalid_payload(result, &rig.case("foreign claims into"));
        }
        assert_eq!(other.tap.io_on(me()), there, "{}", rig.case("no I/O on the foreign storage"));
        assert_refused_rollback(outcome, &rig.case("boundary"));
        assert_eq!(rig.claims.claimants(&claim_key()), Ok(vec![CONSUMER.to_string()]), "{}", rig.case("unchanged"));
        assert_eq!(other.claims.claimants(&claim_key()), Ok(Vec::new()), "{}", rig.case("foreign ledger empty"));
    }
}

/// Rust twin of `valueTypeStorageBoundaryIsRefused`. The outcome differs by port: every
/// `Arc<dyn Storage>` has an identity (`Arc::as_ptr`), so Rust has no value-type storage and
/// the boundary is ACCEPTED on a storage that is a plain forwarding struct. The Swift twin
/// refuses a value-type Storage with storeUnavailable.
#[test]
fn value_type_storage_boundary_is_refused() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        let begun = boundary(&rig.store, |rows| rig.store.begin_shadow_generation_into(&[MODEL], rows));
        assert_eq!(begun, Ok(HashMap::from([(MODEL.to_string(), 1)])), "{}", rig.case("boundary accepted"));
        assert_eq!(
            rig.registry(MODEL),
            Some(Reg { serving: 0, shadow: Some(1), state: Some("building".to_string()) }),
            "{}",
            rig.case("registry")
        );
    }
}
