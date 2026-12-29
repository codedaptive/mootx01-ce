// codechi:test rit
//! A dream test that runs the live encode queue and its worker threads against
//! the wall clock. The file is over 150 lines because its one test, with its
//! seeded bed and three dream passes, must share one estate and so is not split.

use aria_mcp::{dispatcher::Dispatcher, estate_registry::EstateRegistry};
use serving_lib::JSONRPCRequest;

/// Absent `associates` and explicit `associates="recent"` take the same code path
/// (both use `DEFAULT_PROBE_LIMIT = 50`). Gate A proves this by running three dream
/// passes on a SINGLE estate: absent first, then recent, then all.
///
/// **Single-estate strategy** (why three passes on one estate, not three estates):
/// Every drawer gets a random UUID id, and the ids break the ties in the probe
/// window and in each probe's neighbour order, so two registries seeded with
/// the same 60 items need not probe the same drawers. The thread timing of the
/// corpus's young-basis settle varies too, which changes the basis the drained
/// items are embedded with. An equality assertion across registries is
/// therefore unreliable.
///
/// A single estate sidesteps this: Pass 1 (absent, probe_limit=50) writes the
/// pairs its 50 probes find. Pass 2 (recent) on the SAME estate visits the same
/// 50 probes over the same vectors and finds every pair already in the settled
/// set, writing 0 new associations. If recent used a different probe limit
/// (e.g. `DREAM_ASSOCIATE_ALL_MODE_MAX_PROBE`), it would probe drawers absent never probed and write
/// their new pairs, making `recent_adds > 0` and failing Gate A.
/// Pass 3 (all) confirms the bed is discriminating: the all-mode probe set
/// reaches the drawers outside the 50-probe window and writes pairs that window
/// never initiated.
///
/// Bed: 8 cluster B items ("quantum error qubit alignment N correction"), filed
/// and drained first, then 52 cluster A items ("api timeout endpoint N seconds
/// response time"), filed and drained second. The probe window is
/// `recent_item_ids`: distinct item ids by their newest vector row,
/// `filed_at DESC, item_id ASC`, serving rows only. An item's rows are its
/// corpus row, filed at its capture date, and its structural-fingerprint row,
/// stamped at the instant its drain unit ends. Fingerprint rows count as
/// serving: their model has no registry row, and unregistered models are
/// served at generation 0. Every A capture date is later than every B one,
/// and the test waits for the clock to pass round B's drain before filing
/// round A, so every A drawer's newest row is newer than every B drawer's:
/// the window holds no B drawer. Among the A drawers the order follows each
/// drawer's newest row, its corpus row (A1..A8 carry the latest A capture
/// dates) or its fingerprint row (one instant per drain unit, the tie broken
/// by the drawer's random id), whichever is newer. With `k` non-bed items
/// newer than the A drawers, the window holds 50 - k A drawers and leaves
/// 2 + k of the 52 out; which ones depends on that order. While k < 6, at
/// least 6 - k of A1..A8 are probed.
///
/// The default ensemble is RandomIndexing only, and the in-memory registry
/// installs no model-directory resolver, so no span encoder loads and no bed
/// drawer has a `minilm-v6` row: the sweep's pairs come from the corpus
/// (RandomIndexing) lane, under the basis trained on the whole bed, paired
/// within the proximity threshold (Hamming distance 64). A B content and an
/// A content share at most their number token (when both numbers are equal, 1..8);
/// every other word differs.
/// How close the pairs sit is a property of this seeded content under that
/// basis, not of the code, so the test asserts only the pass counts: Pass 1
/// writes some pairs, Pass 2 none, and Pass 3 some that the window's probes
/// did not write.
/// Per-item event times preserve the January/June temporal-scoring inputs.
///
/// Mutation gate: wiring `recent` to `DREAM_ASSOCIATE_ALL_MODE_MAX_PROBE` in
/// `v2/dream/` makes Pass 2 probe the drawers outside the window and write N > 0
/// new associations, failing `assert_eq!(recent_adds, 0)` immediately.
#[test]
fn dream_associates_absent_and_recent_are_identical() {
    use locus_kit::{drawer_operational::CaptureChannel, estate_types::LatticeAnchor, frames::CaptureFrame};

    let registry = EstateRegistry::new_inmemory();
    let now = aria_mcp::dispatch::wall_now();
    // The batch import seam files each cluster in one call, preserving the
    // individual January/June event times for temporal scoring. Filing admission
    // is not the subject; all three dream passes use the wire.
    let mut coord = registry.coord.lock().unwrap();
    // Two import rounds, B then A, with the clock past round B's drain before
    // round A is filed: every A row is then newer than every B row, and the
    // 50-probe window holds A drawers only.
    for (count, room, event_base) in [(8, "study", 1_767_225_600_000_i64), (52, "api", 1_780_272_000_000_i64)] {
        let frames = (1..=count).map(|i| {
            let content = if room == "study" {
                format!("quantum error qubit alignment {i} correction")
            } else {
                format!("api timeout endpoint {i} seconds response time")
            };
            let mut frame = CaptureFrame::new(&content, CaptureChannel::Typed, room,
                LatticeAnchor::udc("0"), "aria-mcp-tests", "default");
            frame.subject = Some(content);
            frame.wing = Some(room.to_owned());
            frame.event_time = Some(event_base + i * 1_000);
            // B is filed at now+1..now+8; A at now+60 down to now+9, so A1..A8
            // are the newest A drawers.
            frame.capture_date = Some(if room == "study" { now + i } else { now + 8 + (53 - i) });
            frame
        }).collect();
        coord.capture_batch(&registry.default.handle, frames, now).expect("seed association bed");
        coord.enqueue_missing_drawers(&registry.default.handle, None, now).unwrap();
        coord.await_encode_drain(&registry.default.handle).unwrap();
        coord.corpus_for(&registry.default.handle)
            .expect("the default estate must carry a corpus engine to index the bed")
            .reindex(now).unwrap();
        // The drain stamped this round's fingerprint rows from the system clock
        // before `await_encode_drain` returned, so they are at or before
        // `round_done`. Waiting for the clock to pass it makes the next round's
        // stamps strictly later. Sleep, not spin: the clock counts whole
        // milliseconds, so a 1 ms sleep loses nothing and yields the core.
        let round_done = aria_mcp::dispatch::wall_now();
        while aria_mcp::dispatch::wall_now() <= round_done {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }
    drop(coord);
    let dispatcher = Dispatcher::new(registry, "aria-mcp-test", "test", "test-serial", None);

    // ── Pass 1: absent associates (None path) ────────────────────────────────
    // Probes the drawers in the 50-slot window and writes the pairs they find.
    // Non-zero result confirms the probe set is non-trivial.
    let absent_req = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(serde_json::json!({
        "jsonrpc": "2.0", "id": 1,
        "method": "tools/call",
        "params": { "name": "moot_dream", "arguments": { "now": "2026-08-01T00:00:00Z" } }
    })).unwrap())
    .expect("absent tools/call must decode");
    let absent_resp = serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&absent_req).encoded())
        .expect("response must serialize");
    assert!(
        absent_resp.get("error").is_none(),
        "absent associates must not error; response: {absent_resp:?}"
    );
    let absent_written = absent_resp["result"]["structuredContent"]["data"]["associationsWritten"]
        .as_u64()
        .expect("absent-mode must carry associationsWritten in structuredContent.data");
    assert!(
        absent_written > 0,
        "absent-mode must write >0 associations on the seeded bed; got {absent_written}; data: {}",
        absent_resp["result"]["structuredContent"]["data"]
    );

    // ── Pass 2: explicit associates="recent" — Gate A ────────────────────────
    // Same estate, same settled set from Pass 1. If recent uses probe_limit=50
    // (same as absent), it visits the same 50 probes and finds every candidate
    // pair already settled — writes 0 new associations.
    //
    // Neuter check: if recent is wired to `DREAM_ASSOCIATE_ALL_MODE_MAX_PROBE` it probes the drawers
    // outside the window (absent never probed those), writes N > 0 new associations,
    // and this assert_eq FAILS — that is the mutation gate firing correctly.
    let recent_req = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(serde_json::json!({
        "jsonrpc": "2.0", "id": 1,
        "method": "tools/call",
        "params": { "name": "moot_dream", "arguments": { "now": "2026-08-01T00:00:00Z", "associates": "recent" } }
    })).unwrap())
    .expect("recent tools/call must decode");
    let recent_resp = serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&recent_req).encoded())
        .expect("response must serialize");
    assert!(
        recent_resp.get("error").is_none(),
        "associates=recent must not error; response: {recent_resp:?}"
    );
    let recent_adds = recent_resp["result"]["structuredContent"]["data"]["associationsWritten"]
        .as_u64()
        .expect("recent-mode must carry associationsWritten in structuredContent.data");
    // Gate A: any structural divergence between the None path and the "recent"
    // path (e.g. a different probe limit) would mean recent reaches items that
    // absent did not probe and writes new associations,
    // making recent_adds > 0.
    assert_eq!(
        recent_adds, 0,
        "Gate A: recent must add ZERO new associations on an already-settled estate \
         (absent wrote {absent_written}; a non-zero recent_adds means recent probes \
         items absent did not, proving the probe limits differ); data: {}",
        recent_resp["result"]["structuredContent"]["data"]
    );

    // ── Pass 3: associates="all" — discriminator ─────────────────────────────
    // Same estate again; settled set now contains all absent associations.
    // The all-mode probe_limit=10_000 reaches every drawer, including the B
    // drawers outside the 50-probe window, and writes pairs for drawers that
    // window did not reach (the test asserts only the count), confirming the
    // bed is wide enough that probe limits are observable
    // (all_adds > 0 means something was genuinely missed by the 50-probe window).
    let all_req = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(serde_json::json!({
        "jsonrpc": "2.0", "id": 1,
        "method": "tools/call",
        "params": { "name": "moot_dream", "arguments": { "now": "2026-08-01T00:00:00Z", "associates": "all" } }
    })).unwrap())
    .expect("all tools/call must decode");
    let all_resp = serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&all_req).encoded())
        .expect("response must serialize");
    assert!(
        all_resp.get("error").is_none(),
        "associates=all must not error; response: {all_resp:?}"
    );
    let all_adds = all_resp["result"]["structuredContent"]["data"]["associationsWritten"]
        .as_u64()
        .expect("all-mode must carry associationsWritten in structuredContent.data");
    assert!(
        all_adds > 0,
        "associates=all must write new associations beyond absent's settled set \
         (items not reached by the 50-probe window); \
         all_adds={all_adds} — if 0 the bed is too small to discriminate probe limits; data: {}",
        all_resp["result"]["structuredContent"]["data"]
    );
}
