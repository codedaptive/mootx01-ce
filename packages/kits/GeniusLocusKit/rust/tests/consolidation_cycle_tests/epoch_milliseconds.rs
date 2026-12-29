// codechi:test rit
// The ms-unit regressions: the 90-day age gate and the 30-day recall-quiet
// window are millisecond-exact on the epoch-millisecond clock.

use genius_locus_kit::brain::consolidation_cycle::ConsolidationConfig;
use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_operational::DrawerFeatureFlags;
use locus_kit::recall_trace_item::RecallTraceItem;
use persistence_kit::timestamp::format_iso8601;
use uuid::Uuid;

use super::support::{capture_at, fingerprint_all, open_one, CLUSTER_BODIES};

// Epoch-millisecond clock for the ms-unit regressions (Swift Date 1700000000.123).
const NOW_MS: i64 = 1_700_000_000_123;
const DAY_MS: i64 = 86_400_000;
const NINETY_DAYS_MS: i64 = 90 * DAY_MS;

/// Four Falcon members filed at one epoch-millisecond instant and fingerprinted
/// at `NOW_MS`, without a sweep or distinct bodies.
fn ms_cluster_estate(filed_at_ms: i64) -> (EstateCoordinator, genius_locus_kit::EstateHandle, Vec<String>) {
    let (coord, handle) = open_one();
    let ids = CLUSTER_BODIES
        .iter()
        .map(|body| capture_at(&coord, &handle, body, filed_at_ms))
        .collect();
    fingerprint_all(&coord, &handle, NOW_MS);
    (coord, handle, ids)
}

/// Constituent rows as the store persists them, so a case reads back what it filed.
fn constituent_rows(
    coord: &EstateCoordinator,
    handle: &genius_locus_kit::EstateHandle,
    ids: &[String],
) -> Vec<locus_kit::drawer::Drawer> {
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    coord.get_drawers(handle, &refs).expect("get drawers")
}

#[test]
fn consolidation_age_gate_uses_epoch_milliseconds() {
    // The 90-day gate is millisecond-exact: `filed_at > cutoff` skips, so the
    // boundary itself is eligible and one millisecond younger is not.
    let cases = [
        ("justunder90d", NOW_MS - NINETY_DAYS_MS + 1),
        ("exact90d", NOW_MS - NINETY_DAYS_MS),
        ("justover90d", NOW_MS - NINETY_DAYS_MS - 1),
    ];
    let observed: Vec<(&str, Vec<i64>, usize, usize)> = cases
        .iter()
        .map(|&(label, filed_at)| {
            let (coord, handle, ids) = ms_cluster_estate(filed_at);
            let persisted: Vec<i64> = constituent_rows(&coord, &handle, &ids)
                .iter()
                .map(|d| d.filed_at)
                .collect();
            let acts = coord
                .consolidation_sweep(&handle, NOW_MS, &ConsolidationConfig::default(), None)
                .expect("consolidation sweep");
            let represented = constituent_rows(&coord, &handle, &ids)
                .iter()
                .filter(|d| (d.operational_bitmap & DrawerFeatureFlags::REPRESENTED_BY_VAGUE) != 0)
                .count();
            (label, persisted, acts, represented)
        })
        .collect();
    let members = CLUSTER_BODIES.len();
    assert_eq!(
        observed,
        vec![
            ("justunder90d", vec![NOW_MS - NINETY_DAYS_MS + 1; members], 0, 0),
            ("exact90d", vec![NOW_MS - NINETY_DAYS_MS; members], 1, members),
            ("justover90d", vec![NOW_MS - NINETY_DAYS_MS - 1; members], 1, members),
        ],
    );
}

#[test]
fn consolidation_recall_quiet_window_uses_epoch_milliseconds() {
    // Members are aged 91 days, so only the recall-quiet window decides. The
    // 30-day window is [NOW_MS - 30d, NOW_MS], inclusive at both bounds.
    let aged = NOW_MS - 91 * DAY_MS;
    let window_start = NOW_MS - 30 * DAY_MS;
    let cases = [
        ("hot1d", NOW_MS - DAY_MS),
        ("hotAtWindowStart", window_start),
        ("quietJustBeforeWindow", window_start - 1),
        ("hotAtNow", NOW_MS),
        ("quietAfterNow", NOW_MS + 1),
    ];
    let observed: Vec<(&str, usize, usize, usize)> = cases
        .iter()
        .map(|&(label, recalled_at)| {
            let (coord, handle, ids) = ms_cluster_estate(aged);
            // Two hot members leave two eligible, below the D5 minimum of 3.
            let traces: Vec<RecallTraceItem> = ids[..2]
                .iter()
                .map(|target| {
                    RecallTraceItem::new(
                        Uuid::new_v4().to_string(),
                        target.clone(),
                        format_iso8601(recalled_at),
                        None,
                        0,
                    )
                })
                .collect();
            coord.insert_recall_traces_at(&handle, &traces, NOW_MS).expect("seed traces");
            let in_window = coord
                .recent_recall_traces(&handle, &format_iso8601(window_start), &format_iso8601(NOW_MS))
                .expect("recent recall traces")
                .len();
            let acts = coord
                .consolidation_sweep(&handle, NOW_MS, &ConsolidationConfig::default(), None)
                .expect("consolidation sweep");
            let represented = constituent_rows(&coord, &handle, &ids)
                .iter()
                .filter(|d| (d.operational_bitmap & DrawerFeatureFlags::REPRESENTED_BY_VAGUE) != 0)
                .count();
            (label, in_window, acts, represented)
        })
        .collect();
    assert_eq!(
        observed,
        vec![
            ("hot1d", 2, 0, 0),
            ("hotAtWindowStart", 2, 0, 0),
            ("quietJustBeforeWindow", 0, 1, CLUSTER_BODIES.len()),
            ("hotAtNow", 2, 0, 0),
            ("quietAfterNow", 0, 1, CLUSTER_BODIES.len()),
        ],
    );
}
