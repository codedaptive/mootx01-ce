// audit_log_fold.rs
//
// Audit-log fold per cookbook § 8.15 (refers back to § 5.3).
//
// This root is over 150 lines only because of its inline tests.

mod audit_log_fold_impl;
mod projected_row_state;

pub use projected_row_state::ProjectedRowState;

pub struct AuditLogFold;

#[cfg(test)]
use substrate_types::{AuditEvent, LatticeAnchor, NounType, RowId};
#[cfg(test)]
use substrate_types::hlc::HLC;

#[cfg(test)]
mod tests {
    use super::*;

    fn hlc(t: i64) -> HLC { HLC::new(t, 0, 1) }
    fn event(row: RowId, t: i64, adjective: i64, operational: i64, provenance: i64, udc: u64) -> AuditEvent {
        AuditEvent { event_id: 0, estate_uuid: 1, row_id: row, hlc: hlc(t), verb: "mutate".into(), before_bitmaps: None, after_bitmaps: (adjective, operational, provenance), before_lattice_anchor: None, after_lattice_anchor: LatticeAnchor::new(udc, 0), actor: "capture".into(), reason: None }
    }

    #[test]
    fn no_events_is_nil() {
        assert_eq!(AuditLogFold::project_current_state(RowId(1), NounType::Drawer, &[]), None);
    }

    #[test]
    fn other_rows_ignored() {
        let events = [event(RowId(2), 10, 5, 0, 0, 1)];
        assert_eq!(AuditLogFold::project_current_state(RowId(1), NounType::Drawer, &events), None);
    }

    #[test]
    fn single_event() {
        let r = RowId(1);
        let proj = AuditLogFold::project_current_state(r, NounType::Drawer, &[event(r, 10, 5, 7, 9, 42)]);
        assert!(proj.is_some());
        let proj = proj.unwrap();
        assert_eq!(proj.adjective_bitmap, 5);
        assert_eq!(proj.operational_bitmap, 7);
        assert_eq!(proj.provenance_bitmap, 9);
        assert_eq!(proj.state_raw, 5);
        assert!(!proj.tombstoned);
        assert_eq!(proj.last_event_hlc, hlc(10));
        assert_eq!(proj.lattice_anchor, LatticeAnchor::new(42, 0));
    }

    #[test]
    fn last_writer_wins() {
        let r = RowId(1);
        let events = [event(r, 10, 1, 0, 0, 1), event(r, 30, 3, 0, 0, 99), event(r, 20, 2, 0, 0, 1)];
        let proj = AuditLogFold::project_current_state(r, NounType::Drawer, &events).unwrap();
        assert_eq!(proj.adjective_bitmap, 3);
        assert_eq!(proj.last_event_hlc, hlc(30));
        assert_eq!(proj.lattice_anchor, LatticeAnchor::new(99, 0));
    }

    #[test]
    fn deterministic_under_permutation() {
        let r = RowId(1);
        let e1 = event(r, 10, 1, 0, 0, 1);
        let e2 = event(r, 20, 2, 0, 0, 1);
        let e3 = event(r, 30, 3, 0, 0, 1);
        let a = AuditLogFold::project_current_state(r, NounType::Drawer, &[e1.clone(), e2.clone(), e3.clone()]);
        let b = AuditLogFold::project_current_state(r, NounType::Drawer, &[e3, e1, e2]);
        assert_eq!(a, b);
    }

    #[test]
    fn as_of_truncation() {
        let r = RowId(1);
        let events = [event(r, 10, 1, 0, 0, 1), event(r, 20, 2, 0, 0, 1), event(r, 30, 3, 0, 0, 1)];
        let at20 = AuditLogFold::project_state_at(r, NounType::Drawer, &events, hlc(20)).unwrap();
        assert_eq!(at20.adjective_bitmap, 2);
        assert_eq!(at20.last_event_hlc, hlc(20));
        let at5 = AuditLogFold::project_state_at(r, NounType::Drawer, &events, hlc(5));
        assert_eq!(at5, None);
    }

    #[test]
    fn tombstone_sticky() {
        let r = RowId(1);
        let events = [event(r, 10, 5, 0, 0, 1), event(r, 20, 33, 0, 0, 1), event(r, 30, 7, 0, 0, 1)];
        let proj = AuditLogFold::project_current_state(r, NounType::Drawer, &events).unwrap();
        assert!(proj.tombstoned);
        assert_eq!(proj.state_raw, 7);
    }

    #[test]
    fn state_raw_masks_low_six_bits() {
        let r = RowId(1);
        let first = event(r, 10, 0x45, 0, 0, 1);
        let single = AuditLogFold::project_current_state(r, NounType::Drawer, &[first.clone()]).unwrap();
        assert_eq!(single.state_raw, 5);
        assert_eq!(single.adjective_bitmap, 0x45);
        assert!(!single.tombstoned);

        let later = AuditLogFold::project_current_state(
            r, NounType::Drawer, &[first, event(r, 20, 0x40 | 33, 0, 0, 1)],
        ).unwrap();
        assert_eq!(later.state_raw, 33);
        assert!(later.tombstoned);
    }

    #[test]
    fn tombstone_on_first_event() {
        let r = RowId(1);
        let first = event(r, 10, 33, 0, 0, 1);
        let single = AuditLogFold::project_current_state(r, NounType::Drawer, &[first.clone()]).unwrap();
        assert!(single.tombstoned);
        assert_eq!(single.state_raw, 33);
        let later = AuditLogFold::project_current_state(
            r, NounType::Drawer, &[first, event(r, 20, 7, 0, 0, 1)],
        ).unwrap();
        assert!(later.tombstoned);
        assert_eq!(later.state_raw, 7);
    }

    #[test]
    fn project_all_as_of_truncates() {
        let r1 = RowId(1);
        let r2 = RowId(2);
        let events = [
            event(r1, 10, 1, 0, 0, 1),
            event(r1, 30, 3, 0, 0, 1),
            event(r2, 40, 2, 0, 0, 1),
        ];
        let at20 = AuditLogFold::project_all(&events, Some(hlc(20)), |_| NounType::Drawer);
        assert_eq!(at20.len(), 1);
        assert_eq!(at20.get(&r1).map(|p| p.adjective_bitmap), Some(1));
        assert_eq!(at20.get(&r1).map(|p| p.last_event_hlc), Some(hlc(10)));
        assert_eq!(at20.get(&r2), None);
        let at30 = AuditLogFold::project_all(&events, Some(hlc(30)), |_| NounType::Drawer);
        assert_eq!(at30.get(&r1).map(|p| p.adjective_bitmap), Some(3));
    }

    #[test]
    fn project_all_groups_by_row() {
        let r1 = RowId(1);
        let r2 = RowId(2);
        let events = [event(r1, 10, 1, 0, 0, 1), event(r2, 15, 2, 0, 0, 1), event(r1, 20, 3, 0, 0, 1)];
        let all = AuditLogFold::project_all(&events, None, |_| NounType::Drawer);
        assert_eq!(all.len(), 2);
        assert_eq!(all.get(&r1).map(|p| p.adjective_bitmap), Some(3));
        assert_eq!(all.get(&r2).map(|p| p.adjective_bitmap), Some(2));
    }
}
