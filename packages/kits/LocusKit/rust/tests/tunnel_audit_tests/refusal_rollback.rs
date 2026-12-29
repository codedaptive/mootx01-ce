// codechi:test rit
//! Refused audit appends and row writes roll the verb back, on both backends.

use persistence_kit::row_key_derivation::deterministic_row_key;
use persistence_kit::*;
use super::support::{NOW, BACKENDS, open_refusing, Refusal, open, tunnel, retired_on_insert, tunnel_row, audit_of, audit_total, retired_tunnel, install_observer};

/// A targeted audit event that fails inside the transaction takes the row with it, on
/// both backends. The fixture is checked first: the targeted event is refused by the
/// direct append, the direct batch append and the transaction-view batch append, while
/// the same event with its own row is accepted (an idempotent re-append, no new event).
#[test]
fn insert_audit_failure_rolls_back() {
    for backend in BACKENDS {
        let refused_row = deterministic_row_key("audit-refused");
        let open = open_refusing(backend, Refusal::AuditOf { row: refused_row, verb: "capture" });
        open.store.add_tunnel_audited(&tunnel("probe-source"), "filer-a", NOW + 1).unwrap();
        let mut events = audit_of(open.store.as_ref(), "probe-source");
        let original = events.remove(0);
        let mut targeted = original.clone();
        targeted.row_id = refused_row;
        let storage = open.store.storage().expect("storage must be available");

        assert!(storage.audit_log().append(targeted.clone()).is_err(), "{backend:?}: direct append refuses");
        assert!(storage.audit_log().append_batch(vec![targeted.clone()]).is_err(), "{backend:?}: direct batch refuses");
        assert!(
            storage
                .transaction(IsolationLevel::Serializable, &mut |txn| txn.audit_log().append_batch(vec![targeted.clone()]))
                .is_err(),
            "{backend:?}: transaction-view batch refuses"
        );
        assert!(storage.audit_log().append(original.clone()).is_ok(), "{backend:?}: an untargeted event is accepted");
        assert!(storage.audit_log().append_batch(vec![original]).is_ok(), "{backend:?}: an untargeted batch is accepted");
        let before = audit_total(open.store.as_ref());

        let result = open.store.add_tunnel_audited(&tunnel("audit-refused"), "filer-a", NOW + 2);
        assert!(result.is_err(), "{backend:?}: the refused audit append fails the insert");
        assert!(open.store.get_tunnel("audit-refused").unwrap().is_none(), "{backend:?}: no row survives");
        assert!(audit_of(open.store.as_ref(), "audit-refused").is_empty(), "{backend:?}: no event survives");
        assert_eq!(audit_total(open.store.as_ref()), before, "{backend:?}: the whole audit log is unchanged");
    }
}

/// A refusal of the tunnel row write leaves no row and no event, on both backends.
#[test]
fn row_failure_has_no_audit() {
    for backend in BACKENDS {
        let open = open_refusing(backend, Refusal::RowInsertOf { id: "row-refused".to_string() });
        let result = open.store.add_tunnel_audited(&tunnel("row-refused"), "filer-a", NOW + 1);
        assert!(result.is_err(), "{backend:?}: the refused row insert fails the call");
        assert!(open.store.get_tunnel("row-refused").unwrap().is_none(), "{backend:?}: no row survives");
        assert!(audit_of(open.store.as_ref(), "row-refused").is_empty(), "{backend:?}: no event for a refused row");

        // An unretire whose targeted row update is refused leaves the whole row and no event.
        let open = open_refusing(backend, Refusal::RowUpdateOf { id: "row-unretire".to_string() });
        open.store.add_tunnel_audited(&retired_on_insert("row-unretire"), "filer-a", NOW + 1).unwrap();
        let row = tunnel_row(open.store.as_ref(), "row-unretire");
        let total = audit_total(open.store.as_ref());
        assert!(
            open.store.unretire_tunnel_audited("row-unretire", "reviewer", NOW + 2).is_err(),
            "{backend:?}: the refused update fails the unretire"
        );
        assert_eq!(tunnel_row(open.store.as_ref(), "row-unretire"), row, "{backend:?}: the whole row is unchanged");
        assert_eq!(audit_total(open.store.as_ref()), total, "{backend:?}: no event survives the refusal");
        assert_eq!(audit_of(open.store.as_ref(), "row-unretire").len(), 1, "{backend:?}: only the insert's event");
    }
}

/// A failed audit append or a failed finish during an unretire leaves the row
/// byte-identical and the event log unchanged, on both backends.
#[test]
fn unretire_audit_failure_preserves_row() {
    for backend in BACKENDS {
        let open = open(backend);
        retired_tunnel(open.store.as_ref(), "unret-finish");
        let row = tunnel_row(open.store.as_ref(), "unret-finish");
        let total = audit_total(open.store.as_ref());
        install_observer(open.store.as_ref(), true);

        assert!(
            open.store.unretire_tunnel_audited("unret-finish", "reviewer", NOW + 2).is_err(),
            "{backend:?}: a refused finish fails the unretire"
        );
        assert_eq!(tunnel_row(open.store.as_ref(), "unret-finish"), row, "{backend:?}: row unchanged");
        assert_eq!(audit_total(open.store.as_ref()), total, "{backend:?}: no event survives");
    }

    for backend in BACKENDS {
        let refused_row = deterministic_row_key("unret-audit");
        let open = open_refusing(backend, Refusal::AuditOf { row: refused_row, verb: "mutate" });
        retired_tunnel(open.store.as_ref(), "unret-audit");
        let row = tunnel_row(open.store.as_ref(), "unret-audit");
        let total = audit_total(open.store.as_ref());

        assert!(
            open.store.unretire_tunnel_audited("unret-audit", "reviewer", NOW + 2).is_err(),
            "{backend:?}: the refused mutate append fails the unretire"
        );
        assert_eq!(tunnel_row(open.store.as_ref(), "unret-audit"), row, "{backend:?}: the row keeps its retired bit");
        assert_eq!(audit_total(open.store.as_ref()), total, "{backend:?}: no event survives the refusal");
    }
}
