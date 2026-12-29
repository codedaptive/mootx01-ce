// codechi:test rit
// A capture batch leaves the same estate as the same frames captured one at a time.
// Over 150 lines: the tests that a capture batch leaves the same estate as one-at-a-time capture; the conversion splits a test file only past 300 lines.

use corpus_kit_providers::wing_lexicon_store::WingLexiconStore;
use locus_kit::adjectives::State;
use locus_kit::frames::CaptureFrame;
use persistence_kit::{Storage, StorageRow, TypedValue};
use std::collections::BTreeMap;
use std::sync::Arc;

use super::test_support::{drawer_state, frame, int, open, rows, text, NOW};

/// Everything a capture batch leaves behind that the equivalence compares:
/// per input position, the drawer's content, state and lineage; the
/// supersedes tunnels by position; each wing's counts blob bytes and
/// document count; the references (revision, digest) by position. Drawer
/// ids are random per estate, so every id is renamed to its position
/// before comparison: in the blob too, where the membership revision
/// names the last folded source.
#[allow(clippy::type_complexity)]
fn snapshot(backing: &Arc<dyn Storage>, order: &[String]) -> (Vec<(String, i64, String)>, Vec<String>, Vec<(Vec<u8>, i64)>, Vec<(String, i64, String)>, Vec<String>) {
    let name: BTreeMap<&str, String> = order.iter().enumerate().map(|(i, id)| (id.as_str(), format!("{i:036}"))).collect();
    let rename = |s: &str| -> String { name.iter().fold(s.to_string(), |acc, (id, pos)| acc.replace(id, pos)) };
    let drawers = rows(backing, "drawers");
    let by_id: BTreeMap<String, &StorageRow> = drawers.iter().map(|r| (text(r, "id"), r)).collect();
    let lineage_pos = |l: &str| order.iter().position(|id| text(by_id[id.as_str()], "lineageID") == l).unwrap();
    let drawer_rows = order.iter().map(|id| {
        let r = by_id[id.as_str()];
        (text(r, "content"), int(r, "adjectiveBitmap") & 0x3f, format!("lineage of {}", lineage_pos(&text(r, "lineageID"))))
    }).collect();
    let mut tunnels: Vec<String> = rows(backing, "tunnels").iter().map(|t| format!("{}|{}/{}|{}/{}",
        rename(&text(t, "id")), text(t, "sourceWing"), text(t, "sourceRoom"),
        text(t, "targetWing"), text(t, "targetRoom"))).collect();
    tunnels.sort();
    let mut counts: Vec<(Vec<u8>, i64)> = rows(backing, "corpus_provider_counts").iter().map(|r| {
        let Some(TypedValue::Blob(bytes)) = r.get("counts") else { panic!("counts blob") };
        (rename(std::str::from_utf8(bytes).expect("canonical JSON blob")).into_bytes(), int(r, "doc_count"))
    }).collect();
    counts.sort();
    let mut refs: Vec<(String, i64, String)> = rows(backing, "corpus_provider_count_references").iter()
        .map(|r| (rename(&text(r, "content_id")), int(r, "revision"), text(r, "digest"))).collect();
    refs.sort();
    // Every drawer's audit events in HLC order: (position, verb, reason).
    // Equal across the two estates means the same events in the same
    // order: capture then flip per superseding drawer, same verb, same
    // cascade reason.
    let mut events = Vec::new();
    for id in order {
        let row = uuid::Uuid::parse_str(id).unwrap();
        events.extend(backing.audit_log().events_for_row(row).unwrap());
    }
    events.sort_by_key(|a| a.hlc);
    let audit = events.iter().map(|e| format!("{}|{}|{}",
        rename(&e.row_id.to_string()), e.verb, e.reason.clone().unwrap_or_default())).collect();
    (drawer_rows, tunnels, counts, refs, audit)
}

/// Batch == one at a time. The same seeds, then one mixed batch (fresh
/// drawers into two wings, supersedes in both wings, two frames of one
/// lineage) through `capture_batch`, against the same frames written one
/// `capture` at a time in input order, on a second estate. Drawers,
/// tunnels, the counts blob byte for byte, the references and the audit
/// log in HLC order must be equal, and the mixed batch decodes each
/// wing's counts row once.
#[test]
// slow: coordinator captures write SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn batch_equals_one_at_a_time() {
    let lineages: Vec<uuid::Uuid> = (0..6).map(|_| uuid::Uuid::new_v4()).collect();
    let wing = |i: usize| if i % 2 == 0 { "First" } else { "Second" };
    let seed_frames = || lineages.iter().enumerate()
        .map(|(i, l)| frame(&format!("seed {i} alpha beta topic {}", i % 3), wing(i), Some(*l))).collect::<Vec<_>>();
    // Fresh and superseding frames interleaved in the input: every seed
    // revised, then a second revision of lineage 0 last, which must
    // supersede the batch's own first revision.
    let mixed = || {
        let fresh: Vec<CaptureFrame> = (0..4).map(|i| frame(&format!("fresh {i} gamma delta topic {}", i % 2), wing(i), None)).collect();
        let mut superseding: Vec<CaptureFrame> = lineages.iter().enumerate()
            .map(|(i, l)| frame(&format!("revised {i} epsilon topic {}", i % 2), wing(i), Some(*l))).collect();
        superseding.push(frame("revised again zeta topic", wing(0), Some(lineages[0])));
        let mut out = Vec::new();
        let mut fi = fresh.into_iter(); let mut si = superseding.into_iter();
        loop {
            match (si.next(), fi.next()) {
                (None, None) => break,
                (a, b) => { out.extend(a); out.extend(b); }
            }
        }
        out
    };

    let (mut batched, bh, batch_backing) = open();
    let batch_seeds = batched.capture_batch(&bh, seed_frames(), NOW).unwrap();
    let before = WingLexiconStore::counts_decodes_on_this_thread();
    let batch_out = batched.capture_batch(&bh, mixed(), NOW + 1).unwrap();
    assert_eq!(WingLexiconStore::counts_decodes_on_this_thread() - before, 2,
        "a mixed batch decodes each of its two wings' counts row once");
    let batch_order: Vec<String> = batch_seeds.iter().chain(&batch_out).map(|d| d.id.clone()).collect();

    let (mut single, sh, single_backing) = open();
    let single_seeds = single.capture_batch(&sh, seed_frames(), NOW).unwrap();
    let mut single_order: Vec<String> = single_seeds.iter().map(|d| d.id.clone()).collect();
    for frame in mixed() {
        single_order.push(single.capture(&sh, frame, NOW + 1).unwrap().id);
    }

    let batch_snapshot = snapshot(&batch_backing, &batch_order);
    let single_snapshot = snapshot(&single_backing, &single_order);
    assert_eq!(batch_snapshot.0, single_snapshot.0, "drawers");
    assert_eq!(batch_snapshot.1, single_snapshot.1, "supersedes tunnels");
    assert_eq!(batch_snapshot.2, single_snapshot.2, "counts blob bytes and document count");
    assert_eq!(batch_snapshot.3, single_snapshot.3, "references");
    assert_eq!(batch_snapshot.4, single_snapshot.4, "audit events in HLC order");
    // Audit and clock order equal input order: the batch's captures, in
    // HLC order, are positions 6.. ascending.
    let captures: Vec<String> = batch_snapshot.4.iter()
        .filter(|e| e.contains("|capture|")).skip(6).map(|e| e[..36].to_string()).collect();
    let expected: Vec<String> = (6..batch_order.len()).map(|i| format!("{i:036}")).collect();
    assert_eq!(captures, expected, "captures in input order");
    // The second revision of lineage 0 (last in the input) superseded the
    // batch's own first revision of it (position 6, the first input frame).
    assert!(batch_snapshot.1.iter().any(|t| t.starts_with(&format!("supersedes:{:036}:{:036}|", batch_order.len() - 1, 6))));
    assert_eq!(batch_snapshot.4.iter().filter(|e| e.contains("|supersession cascade, lineageID ")).count(), 7,
        "one cascade flip per superseding drawer: {:?}", batch_snapshot.4);
}

/// Two frames of a lineage the store has never seen, in one batch: the
/// second supersedes the first (one active head, one tunnel), and the
/// result equals writing the frames one `capture` at a time in input order.
#[test]
fn two_frames_of_a_new_lineage_leave_one_active_head() {
    let lineage = uuid::Uuid::new_v4();
    let frames = || vec![
        frame("new lineage first draft alpha", "First", Some(lineage)),
        frame("unrelated fresh note beta", "First", None),
        frame("new lineage second draft gamma", "First", Some(lineage)),
    ];
    let (mut batched, bh, batch_backing) = open();
    let out = batched.capture_batch(&bh, frames(), NOW).unwrap();
    let order: Vec<String> = out.iter().map(|d| d.id.clone()).collect();
    assert_eq!(drawer_state(&batch_backing, &order[0]), State::Superseded.raw_value());
    assert_eq!(drawer_state(&batch_backing, &order[2]), State::Active.raw_value());
    let active_heads = rows(&batch_backing, "drawers").iter()
        .filter(|r| text(r, "lineageID") == lineage.to_string() && int(r, "adjectiveBitmap") & 0x3f == State::Active.raw_value())
        .count();
    assert_eq!(active_heads, 1, "one active head per lineage");

    let (single, sh, single_backing) = open();
    let single_order: Vec<String> = frames().into_iter().map(|f| single.capture(&sh, f, NOW).unwrap().id).collect();
    assert_eq!(snapshot(&batch_backing, &order), snapshot(&single_backing, &single_order));
    assert!(snapshot(&batch_backing, &order).1.iter().any(|t| t.starts_with(&format!("supersedes:{:036}:{:036}|First/notes|First/notes", 2, 0))));
}

