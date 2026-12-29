//! Shared setup for the tests in main.rs: substrate snapshots compared whole to show a
//! refused write changed nothing, and the fixtures that build and refuse on a substrate.

use substrate_lib::verbs::{LatticeAnchor, NounType, RowId, RowState, Substrate, SubstrateError};
use substrate_types::fingerprint256::Fingerprint256;
use substrate_types::hlc::{HLCError, HLC};
use substrate_types::{MatrixF, MatrixO, MatrixT};

pub(crate) const ESTATE: u128 = 0x0123_4567_89ab_cdef_fedc_ba98_7654_3210;

#[derive(Debug, PartialEq)]
struct RowSnapshot {
    key: RowId,
    id: RowId,
    noun_type: NounType,
    state: RowState,
    adjective_bitmap: i64,
    operational_bitmap: i64,
    provenance_bitmap: i64,
    fingerprint: Fingerprint256,
    lattice_anchor: LatticeAnchor,
    lineage_id: Option<RowId>,
    content: Option<Vec<u8>>,
}

#[derive(Debug, PartialEq)]
struct EventSnapshot {
    event_id: u128,
    estate_uuid: u128,
    row_id: RowId,
    hlc: HLC,
    verb: String,
    actor: String,
    before_bitmaps: Option<(i64, i64, i64)>,
    after_bitmaps: (i64, i64, i64),
    before_lattice_anchor: Option<LatticeAnchor>,
    after_lattice_anchor: LatticeAnchor,
    reason: Option<String>,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Snapshot {
    hlc: HLC,
    row_count_active: i64,
    matrix_f: MatrixF,
    matrix_o: MatrixO,
    matrix_t: MatrixT,
    rows: Vec<RowSnapshot>,
    audit_events: Vec<EventSnapshot>,
}

pub(crate) fn snapshot(s: &Substrate) -> Snapshot {
    let mut rows: Vec<_> = s.rows.iter().map(|(key, row)| RowSnapshot {
        key: *key,
        id: row.id,
        noun_type: row.noun_type,
        state: row.state,
        adjective_bitmap: row.adjective_bitmap,
        operational_bitmap: row.operational_bitmap,
        provenance_bitmap: row.provenance_bitmap,
        fingerprint: row.fingerprint,
        lattice_anchor: row.lattice_anchor,
        lineage_id: row.lineage_id,
        content: row.content.clone(),
    }).collect();
    rows.sort_by_key(|row| row.key.0);
    Snapshot {
        hlc: s.hlc,
        row_count_active: s.row_count_active,
        matrix_f: s.matrix_f.clone(),
        matrix_o: s.matrix_o.clone(),
        matrix_t: s.matrix_t.clone(),
        rows,
        audit_events: s.audit_events.iter().map(|event| EventSnapshot {
            event_id: event.event_id,
            estate_uuid: event.estate_uuid,
            row_id: event.row_id,
            hlc: event.hlc,
            verb: event.verb.clone(),
            actor: event.actor.clone(),
            before_bitmaps: event.before_bitmaps,
            after_bitmaps: event.after_bitmaps,
            before_lattice_anchor: event.before_lattice_anchor,
            after_lattice_anchor: event.after_lattice_anchor,
            reason: event.reason.clone(),
        }).collect(),
    }
}

pub(crate) fn anchor() -> LatticeAnchor {
    LatticeAnchor::new(0x0a0a_0000_0000_0000, 0x1234)
}

pub(crate) fn fingerprint() -> Fingerprint256 {
    Fingerprint256::new(1, 2, 3, 4)
}

pub(crate) fn capture(s: &mut Substrate) -> Result<RowId, SubstrateError> {
    s.capture(NounType::Drawer, 0, 7, 9, anchor(), fingerprint(), None,
              Some(b"content".to_vec()), "actor", 0.0)
}

pub(crate) fn populated() -> (Substrate, RowId, RowId) {
    let mut s = Substrate::new(ESTATE, HLC::new(1, 0, 1));
    let drawer = capture(&mut s).unwrap();
    let proposal = s.capture(NounType::Proposal, 1 | (3 << 18), 7, 9,
        anchor(), fingerprint(), Some(drawer), Some(b"proposal".to_vec()), "actor", 0.0).unwrap();
    (s, drawer, proposal)
}

pub(crate) fn assert_refused<T>(s: &mut Substrate, operation: impl FnOnce(&mut Substrate) -> Result<T, SubstrateError>) {
    s.hlc = HLC::new(i64::MAX, i32::MAX, 1);
    let before = snapshot(s);
    assert_eq!(operation(s).err(), Some(SubstrateError::CounterExhausted(HLCError::CounterExhausted)));
    assert_eq!(snapshot(s), before);
}
