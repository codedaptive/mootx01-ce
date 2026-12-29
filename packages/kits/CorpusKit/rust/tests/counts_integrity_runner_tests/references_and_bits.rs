// codechi:test rit
use super::*;

// ─── I-1 stranded reference ──────────────────────────────────────────────────

/// The stranded-reference state as row data: a reference naming a provider generation
/// whose counts row is gone; `remove_content` can leave exactly this, and the population guard reads 50 + 2 = 52 against a store holding 51.
#[test]
fn i1_stranded_reference_is_caught() {
    let st = open_in_memory();
    seed_counts_row(&st, vec![0x01]);
    seed_reference_row(&st, "doc-1");
    st.row_store()
        .delete(
            "corpus_provider_counts",
            &persistence_kit::predicate::StoragePredicate::IsTrue,
        )
        .expect("delete counts row");

    let v = reference_rows_have_live_counts_row(&st, "i1-broken");
    assert_eq!(v.len(), 1, "I-1 must report the stranded reference: {v:?}");
    assert!(v[0].contains("doc-1"), "violation must name the content: {v:?}");
}

#[test]
fn i1_clean_passes() {
    let st = open_in_memory();
    seed_counts_row(&st, vec![0x01]);
    seed_reference_row(&st, "doc-1");

    assert!(
        reference_rows_have_live_counts_row(&st, "i1-clean").is_empty(),
        "I-1 must stay silent when every reference has a counts row"
    );
}

// ─── I-2 dictionary bit with no payload ──────────────────────────────────────

/// A term whose mask still claims a model with no payload rows
/// at all — the dictionary outliving what it describes.
#[test]
fn i2_orphan_model_bit_is_caught() {
    let st = open_in_memory();
    seed_dictionary_row(&st, 1, "stranded", 1i64 << NMF_BIT);

    let v = term_dictionary_has_no_orphan_model_bits(&st, "i2-broken");
    assert_eq!(v.len(), 1, "I-2 must report the orphan model bit: {v:?}");
    assert!(v[0].contains("stranded"), "violation must name the term: {v:?}");
}

/// A ZERO mask is deliberately legal — a name no model currently claims, which
/// `delete_term_payloads_into` produces and the next persist re-sets. If I-2 ever
/// starts firing on it, this catches the over-reach.
#[test]
fn i2_clean_passes() {
    let st = open_in_memory();
    seed_dictionary_row(&st, 1, "unclaimed", 0);
    seed_dictionary_row(&st, 2, "claimed", 1i64 << NMF_BIT);
    seed_payload_row(&st, NMF_BIT, 2);

    assert!(
        term_dictionary_has_no_orphan_model_bits(&st, "i2-clean").is_empty(),
        "I-2 must accept a zero mask and a bit backed by payload"
    );
}

// ─── I-3 payload the dictionary cannot reach ─────────────────────────────────

/// A payload row nothing can reach: no dictionary row maps a term string to
/// this `term_id`, so the bytes are resident and unqueryable.
#[test]
fn i3_payload_without_dictionary_entry_is_caught() {
    let st = open_in_memory();
    seed_payload_row(&st, NMF_BIT, 99);

    let v = term_payload_matches_dictionary(&st, "i3-broken");
    assert_eq!(v.len(), 1, "I-3 must report the undescribed payload: {v:?}");
    assert!(v[0].contains("99"), "violation must name the term_id: {v:?}");
}

/// The subtler case: the dictionary knows the term but does not set THIS
/// model's bit. The payload is still unreachable through it.
#[test]
fn i3_dictionary_missing_model_bit_is_caught() {
    let st = open_in_memory();
    seed_dictionary_row(&st, 7, "mismatched", 1i64 << 1); // claims ppmi-v1 only
    seed_payload_row(&st, NMF_BIT, 7); // payload written for nmf-v1

    let v = term_payload_matches_dictionary(&st, "i3-mismatch");
    assert_eq!(v.len(), 1, "I-3 must report the unset model bit: {v:?}");
}

#[test]
fn i3_clean_passes() {
    let st = open_in_memory();
    seed_dictionary_row(&st, 7, "agreed", 1i64 << NMF_BIT);
    seed_payload_row(&st, NMF_BIT, 7);

    assert!(
        term_payload_matches_dictionary(&st, "i3-clean").is_empty(),
        "I-3 must stay silent when payload and dictionary agree"
    );
}
