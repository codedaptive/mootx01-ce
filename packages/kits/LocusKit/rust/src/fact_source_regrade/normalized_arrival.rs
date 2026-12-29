// One function of 184 lines with its doc comment, and its two private helpers; stays whole under the small-files conversion's no-logic-change rule.
use super::*;

/// An inbound `kg_facts` row this device does not hold yet, filed under the
/// stricter of what the peer sent and what its source holds here (LOCUSKIT_SPEC
/// § FACT_SOURCE_REGRADE, Arrival; [`arrived`]). A fact a peer filed before it
/// saw a re-grade this device already applied would otherwise keep the older
/// access for good: no later trigger reaches it. The rule only tightens what the
/// peer sent: copying a held value over it wholesale could make a fact more
/// exportable or less sensitive here than where it was filed. It applies when
/// the row is active, pending or contested and its source is held. An accepted
/// row under a held source stricter on some field is filed contested with the
/// stricter of each field ([`stricter`]; LOCUSKIT_SPEC § FACT_SOURCE_REGRADE,
/// Receiver, An accepted arrival) and returns an
/// [`ArrivalDemotion`]; under a source no stricter anywhere it is filed as sent,
/// never widened. Every other row passes with its access as sent, and every
/// column but the adjective and the floor bits passes unchanged.
/// An `id` or `sourceDrawerID` sent as anything but text is refused
/// (`TypeMismatch`). The access merge writes no audit event: the row is filed
/// here as it arrives. The derivation receiver accepts such a row as at least
/// as strict as its artifact ([`stored_access_agrees`]).
///
/// The row's filed-access floor (operational bits 17-36; LOCUSKIT_SPEC §
/// FACT_SOURCE_REGRADE, Floor, Arrived):
/// - **New row under a held source:** per field, the stricter of the sender's
///   floor ([`readable_floor`], read only here, its trust not taken:
///   [`without_trust`]) and the fields where the row is
///   filed stricter than the held source ([`stricter_fields`]). A peer can add
///   floor fields, never remove the ones this device's arrival rule sets, so two
///   devices converge after a relaxation instead of one keeping its arrival
///   access. An accepted row filed contested takes the access it was sent with
///   while accepted (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor, Demoted),
///   joined with the sender's floor.
/// - **New row with no held source:** the sender's floor; when the sender sent
///   none, the floor stays unrecorded, and the re-grade that runs when the drawer
///   lands derives it against the landed drawer ([`floor`]).
/// - A covered new row's access is raised to its floor on each field.
/// - A new row with no adjective has the peer's floor bits cleared, and a sent
///   bitmap with bit 17 clear has bits 18-36 cleared.
/// - **Held row:** it keeps a recorded floor whatever the peer sends; when none
///   is recorded, the first upsert that sends an adjective records the held
///   row's floor ([`floor`], against its held source) before the access moves.
///   The access an upsert sends is raised, on each field, to that floor and to
///   the held source's access, so it never lowers a held fact below its
///   source. `kg_facts` sync append-only, so this path is a re-delivery; the
///   rule holds on it anyway.
pub fn normalized_arrival(table: &str, mut values: BTreeMap<String, TypedValue>, rows: &dyn RowStore)
    -> StorageResult<(BTreeMap<String, TypedValue>, Option<ArrivalDemotion>)> {
    if table != "kg_facts" { return Ok((values, None)); }
    // A peer chooses each value's kind. An `id` or `sourceDrawerID` that is not
    // text would be stored (SQLite affinity) past this rule, so it is refused,
    // naming the column, never the value.
    for column in ["id", "sourceDrawerID"] {
        match values.get(column) {
            None | Some(TypedValue::Text(_)) => {}
            Some(other) => return Err(StorageError::TypeMismatch {
                column: column.to_string(),
                expected: ColumnType::Text,
                actual: other.type_description().to_string(),
            }),
        }
    }
    let adjective = readable_adjective(&values)?;
    let held = match values.get("id") {
        Some(id) => rows
            .query("kg_facts", Some(&StoragePredicate::Eq(Column::new("kg_facts", "id"), id.clone())), &[], Some(1), None)?
            .into_iter()
            .next(),
        None => None,
    };
    // The floor is this device's own (`KGFact::ACCESS_FLOOR_RECORDED_FLAG`): a
    // held row keeps the floor it has, whatever the peer sends.
    // An upsert of a held row never lowers its access fields below the floor
    // (the held row's recorded floor, or, when none is recorded, the fields its
    // stored access holds stricter than its held source): the peer's sent
    // access is raised to it. When the upsert sends access and no floor is
    // recorded yet, the floor is recorded in the same write, before the access
    // moves: an unrecorded floor is read from the current access, so a write
    // that moved it without recording would make the moved value the floor.
    if let Some(held) = held {
        let held_operational = bits(held.get("operationalBitmap"));
        let held_source = match crate::id_binding::storage_id_text(held.get("sourceDrawerID")) {
            Some(source_id) if !source_id.is_empty() =>
                source_row(&source_id, rows)?.map(|source| bits(source.get("adjectiveBitmap"))),
            _ => None,
        };
        let held_floor = floor(held_operational, bits(held.get("adjectiveBitmap")), held_source);
        let sent_operational = sent_bits(values.get("operationalBitmap"));
        if let Some(adjective) = adjective {
            let operational = sent_operational.unwrap_or(held_operational);
            let recorded = if held_operational & KGFact::ACCESS_FLOOR_RECORDED_FLAG != 0 {
                (operational & !KGFact::ACCESS_FLOOR_MASK) | (held_operational & KGFact::ACCESS_FLOOR_MASK)
            } else {
                recording_floor(operational, held_floor)
            };
            set_bits(&mut values, "operationalBitmap", recorded);
            // The sent access is raised to the floor and to the held source's
            // access: a per-field floor leaves the unfloored fields at their
            // laxest, so the floor alone would let a re-delivered row lower a
            // held fact below its source, which no arrival may do.
            let bound = held_source.map_or(held_floor, |source| stricter(held_floor, source & ACCESS_MASK));
            let floored = stricter(adjective, bound);
            if floored != adjective {
                set_bits(&mut values, "adjectiveBitmap", floored);
            }
        } else if let Some(sent) = sent_operational {
            set_bits(&mut values, "operationalBitmap",
                (sent & !KGFact::ACCESS_FLOOR_MASK) | (held_operational & KGFact::ACCESS_FLOOR_MASK));
        }
        return Ok((values, None));
    }
    // A new row with no adjective: no floor is taken from the peer, and none is
    // recorded (it reads as the access the row is stored with).
    let Some(adjective) = adjective else {
        if let Some(sent) = sent_bits(values.get("operationalBitmap")) {
            set_bits(&mut values, "operationalBitmap", sent & !KGFact::ACCESS_FLOOR_MASK);
        }
        return Ok((values, None));
    };
    let sent_operational = sent_bits(values.get("operationalBitmap"));
    // The sender's floor, validated as the adjective is; read only here,
    // without its trust ([`without_trust`]).
    let sender_floor = readable_floor(sent_operational)?.map(without_trust);
    let mut filed = adjective;
    // `None`: no floor recorded (no held source and none sent).
    let mut floor_access = sender_floor;
    let mut demotion = None;
    if let (Some(TypedValue::Text(fact_id)), Some(TypedValue::Text(source_id))) =
        (values.get("id").cloned(), values.get("sourceDrawerID").cloned())
    {
        if !source_id.is_empty() && (covers(adjective) || is_accepted(adjective)) {
            if let Some(source) = source_row(&source_id, rows)? {
                let held_source = bits(source.get("adjectiveBitmap"));
                let sent = sender_floor.unwrap_or(LAXEST_ACCESS);
                if is_accepted(adjective) {
                    // The stricter of each field, as a demotion on a held fact
                    // takes; its floor is the access it held while accepted
                    // (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor, Demoted).
                    let stricter_access = stricter(adjective, held_source);
                    if stricter_access != adjective {
                        // Names no peer-sent value, as the seam's other refusals do.
                        filed = demoted(stricter_access, sent_operational.unwrap_or(0),
                            sent_bits(values.get("provenanceBitmap")).unwrap_or(0))
                            .map_err(|error| StorageError::ConstraintViolation {
                                detail: format!("an accepted kg_facts row cannot be filed contested: {error}"),
                            })?;
                        demotion = Some(ArrivalDemotion { fact_id, source_id, sent: adjective });
                        floor_access = Some(stricter(adjective & ACCESS_MASK, sent));
                    } else {
                        floor_access = Some(stricter(stricter_fields(adjective, held_source), sent));
                    }
                } else {
                    filed = arrived(adjective, held_source);
                    floor_access = Some(stricter(stricter_fields(filed, held_source), sent));
                }
            }
        }
    }
    // A covered row is filed at least at its floor on each field.
    if let Some(floor_access) = floor_access {
        if covers(filed) { filed = stricter(filed, without_i22(floor_access)); }
    }
    // The floor is this device's rule, never the bits the peer sent as they
    // are: recorded when there is one, cleared otherwise.
    let written_operational = match (floor_access, sent_operational) {
        (Some(floor_access), sent) => Some(recording_floor(sent.unwrap_or(0), floor_access)),
        (None, Some(sent)) => Some(sent & !KGFact::ACCESS_FLOOR_MASK),
        (None, None) => None,
    };
    if demotion.is_some() {
        // A demoted arrival passes the table check again over the row as
        // written (its floor raise and recorded floor), as the held-fact
        // demotion does over its written row. The state is already contested,
        // so `demoted` leaves the bits as they are.
        filed = demoted(filed, written_operational.unwrap_or(0), sent_bits(values.get("provenanceBitmap")).unwrap_or(0))
            .map_err(|error| StorageError::ConstraintViolation {
                detail: format!("an accepted kg_facts row cannot be filed contested: {error}"),
            })?;
    }
    if filed != adjective {
        set_bits(&mut values, "adjectiveBitmap", filed);
    }
    if let Some(written_operational) = written_operational {
        set_bits(&mut values, "operationalBitmap", written_operational);
    }
    Ok((values, demotion))
}

/// An integer or bitmap value's bits; `None` for anything else or nothing. The
/// seam has refused a non-integer `operationalBitmap` before this runs
/// ([`crate::inbound_sync`]'s device-local bits).
fn sent_bits(value: Option<&TypedValue>) -> Option<i64> {
    match value {
        Some(TypedValue::Int(v)) | Some(TypedValue::Bitmap(v)) => Some(*v),
        _ => None,
    }
}

/// Writes `value` into `values[column]`, keeping the kind the peer sent (int or
/// bitmap); a bitmap when the peer sent none.
fn set_bits(values: &mut BTreeMap<String, TypedValue>, column: &str, value: i64) {
    let typed = match values.get(column) {
        Some(TypedValue::Int(_)) => TypedValue::Int(value),
        _ => TypedValue::Bitmap(value),
    };
    values.insert(column.to_string(), typed);
}
