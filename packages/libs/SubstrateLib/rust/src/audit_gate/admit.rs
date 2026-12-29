use substrate_kernel::bit_field;
use crate::row_state::{self, BitmapFields, RowState, RowVerb};
use crate::verbs::{AuditEvent, LatticeAnchor, NounType, RowId};
use substrate_types::hlc::HLC;
use super::{content_id, recorded_event_names, Column, FieldWrite, GateViolation, Vocabulary};

/// Admit a write. Pure. Returns the canonical event (with its
/// deterministic `event_id`) or a violation.
///
/// `verb` drives the state check. `event` is the verb name the event
/// records, `None` for `verb`'s own token; any other name must be registered
/// for `verb` in [`recorded_event_names`] or the write is refused
/// (`UnregisteredEventName`). A writer whose event has its own name
/// (`contestFromSourceRegrade` on `Contest`, or `regradeFromSource` on
/// `Mutate`) passes it here, and the content id is computed over the recorded
/// name, so the id always matches the stored event. `reason` is the caller's
/// annotation, recorded as given and not part of the content id.
#[allow(clippy::too_many_arguments)] // admit takes the write envelope as separate arguments, as Swift AuditGate.admit does
pub fn admit(
    estate_uuid: u128,
    row_id: RowId,
    _noun_type: NounType,
    verb: RowVerb,
    prior: Option<BitmapFields>,
    prior_lattice_anchor: Option<LatticeAnchor>,
    writes: &[FieldWrite],
    after_lattice_anchor: LatticeAnchor,
    vocabulary: &Vocabulary,
    hlc: HLC,
    actor: &str,
    event: Option<&str>,
    reason: Option<String>,
) -> Result<AuditEvent, GateViolation> {

    // 0. recorded name: the verb's own token, or a name registered for it
    if let Some(name) = event {
        if name != verb.token() && !recorded_event_names(verb).contains(&name) {
            return Err(GateViolation::UnregisteredEventName(verb.token().to_string(), name.to_string()));
        }
    }

    // 1. vocabulary + value gate
    for w in writes {
        match vocabulary.slot_for(&w.slot) {
            None => return Err(GateViolation::UndeclaredField(w.slot.label.clone())),
            Some(declared) => {
                if !declared.admits_value(w.value) {
                    return Err(GateViolation::IllegalValue(declared.label.clone(), w.value));
                }
            }
        }
    }

    // 2. read-modify-write, preserving unaddressed bits
    let base = prior.unwrap_or(BitmapFields { adjective: 0, operational: 0, provenance: 0 });
    let mut adjective = base.adjective as i64;
    let mut operational = base.operational as i64;
    let mut provenance = base.provenance as i64;
    for w in writes {
        match w.slot.column {
            Column::Adjective => adjective = bit_field::write_field(w.value, adjective, w.slot.shift, w.slot.width),
            Column::Operational => operational = bit_field::write_field(w.value, operational, w.slot.shift, w.slot.width),
            Column::Provenance => provenance = bit_field::write_field(w.value, provenance, w.slot.shift, w.slot.width),
        }
    }

    // 3. basis gate. State is verb-driven: the state the write encodes must
    //    be exactly what `verb` produces.
    //    An undeclared prior state raw (one that is not a `RowState`) decodes
    //    to `Rejected`, not `Active`. This fails closed: `Rejected` has one
    //    outgoing edge, Tombstone, so a corrupt prior row cannot be promoted or
    //    mutated, but it can still be tombstoned.
    let prior_state = RowState::from_raw((bit_field::extract_field(base.adjective as i64, 0, 6)) as u8)
        .unwrap_or(RowState::Rejected);
    let merged = BitmapFields { adjective: adjective as u64, operational: operational as u64, provenance: provenance as u64 };
    let written_state = RowState::from_raw((bit_field::extract_field(adjective, 0, 6)) as u8);
    if prior.is_none() {
        // Capture: require the capture verb and a legal initial state.
        match written_state {
            Some(ws) if verb == RowVerb::Capture && (ws == RowState::Active || ws == RowState::Pending) => {
                if let Err(e) = row_state::check_forbidden_combinations(ws, merged) {
                    return Err(GateViolation::BasisViolation(e));
                }
            }
            _ => return Err(GateViolation::StateInconsistentWithVerb(verb.token().to_string())),
        }
    } else {
        // Mutation: written state must equal the verb's transition result.
        match row_state::validate(prior_state, verb, merged) {
            Err(e) => return Err(GateViolation::BasisViolation(e)),
            Ok(next) => {
                if written_state != Some(next) {
                    return Err(GateViolation::StateInconsistentWithVerb(verb.token().to_string()));
                }
            }
        }
    }

    // 4. deterministic content-ID over the wire fields incl. the recorded verb name
    let recorded_verb = event.unwrap_or(verb.token());
    let cid = content_id(estate_uuid, row_id, &hlc, recorded_verb,
                         (adjective, operational, provenance), after_lattice_anchor);

    let admitted = AuditEvent {
        event_id: cid,
        estate_uuid,
        row_id,
        hlc,
        verb: recorded_verb.to_string(),
        before_bitmaps: prior.map(|p| (p.adjective as i64, p.operational as i64, p.provenance as i64)),
        after_bitmaps: (adjective, operational, provenance),
        before_lattice_anchor: prior_lattice_anchor,
        after_lattice_anchor,
        actor: actor.to_string(),
        reason,
    };
    Ok(admitted)
}
