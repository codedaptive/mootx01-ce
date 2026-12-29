// codechi:test rit
// Narrowing table for the ambient feature extractors. Every scaled feature value,
// including NaN,
// the infinities and out-of-range values, must land in the subhash word the
// table names. The table is Rust's `as` semantics written down, so every
// implementation puts the same word into the fingerprint. Each case builds the four subhash
// words by hand and compares the projected fingerprint with the extractor's.
use substrate_ml::feature_extractors::{
    CoreLocationExtractor, CoreLocationSample, EventKitExtractor, EventKitSample, HealthKitExtractor,
    HealthKitSample, ScreenTimeExtractor, ScreenTimeSample, SystemTelemetryExtractor, SystemTelemetrySample,
};
use std::collections::BTreeMap;
use substrate_types::fingerprint256::Fingerprint256;
use substrate_types::fnv::hash64;
use substrate_types::hlc::HLC;
use substrate_types::hyperplane::HyperplaneFamily;
use substrate_types::simhash::fingerprint_from_subhashes;

const FIXTURE: &str = include_str!("../../Tests/SharedVectors/ambient_narrowing.tsv");
const PRIME: u64 = 0x100000001B3;

/// Hyperplane family: seed 0x5A, 64-bit inputs, dense.
fn family() -> [HyperplaneFamily; 4] {
    let seed = [0x5Au8; 32];
    [0, 1, 2, 3].map(|block| HyperplaneFamily::generate(&seed, block, 64, 1.0))
}

fn hlc() -> HLC {
    HLC { physical_time: 1, logical_count: 0, node_id: 1 }
}

#[test]
fn feature_narrowing_matches_shared_table() {
    let family = family();
    let expected = |words: [u64; 4]| -> Fingerprint256 { fingerprint_from_subhashes(&words, &family) };
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    for line in FIXTURE.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')) {
        let f: Vec<&str> = line.split('|').collect();
        let (field, input, narrowed, aux, label) = (f[0], f[1], f[2], f[3], f[4]);
        *seen.entry(field).or_default() += 1;
        let note = format!("{field} {label}");
        match field {
            "healthkit.endDate" | "healthkit.value" => {
                let x: f64 = input.parse().expect(&note);
                let n = narrowed.parse::<i64>().expect(&note) as u64;
                let is_end = field == "healthkit.endDate";
                let sample = HealthKitSample {
                    quantity_type: "stepCount".into(),
                    value: if is_end { 1234.0 } else { x },
                    unit: "count".into(),
                    start_date: 1000.0,
                    end_date: if is_end { x } else { 2000.0 },
                    source_device: "Watch".into(),
                };
                let got = HealthKitExtractor { hyperplanes: &family }.extract(&sample, hlc(), 1);
                let words = [
                    hash64("stepCount"),
                    if is_end { 1_234_000_000 } else { n },
                    if is_end { n } else { 2_000_000 },
                    hash64("Watch"),
                ];
                assert_eq!(got.fingerprint, expected(words), "{note}");
            }
            "eventkit.startDate" => {
                let x: f64 = input.parse().expect(&note);
                let n = narrowed.parse::<i64>().expect(&note) as u64;
                let sample = EventKitSample {
                    event_identifier: "E1".into(),
                    title: "Standup".into(),
                    start_date: x,
                    end_date: 2000.0,
                    calendar_identifier: "work".into(),
                    attendees: vec!["bob".into(), "alice".into()],
                    location: "Room 1".into(),
                };
                let got = EventKitExtractor { hyperplanes: &family }.extract(&sample, hlc(), 1);
                let mut att: u64 = 0xCBF29CE484222325;
                for a in ["alice", "bob"] {
                    att = (att ^ hash64(a)).wrapping_mul(PRIME);
                }
                assert_eq!(got.fingerprint, expected([hash64("Standup"), n, hash64("work"), att]), "{note}");
            }
            "corelocation.latitude" | "corelocation.altitude" => {
                let x: f64 = input.parse().expect(&note);
                let n: i64 = narrowed.parse().expect(&note);
                let is_lat = field == "corelocation.latitude";
                let sample = CoreLocationSample {
                    latitude: if is_lat { x } else { 37.33 },
                    longitude: -122.03,
                    altitude: if is_lat { 10.0 } else { x },
                    speed: 1.0,
                    course: 90.0,
                    timestamp: 1.0,
                    horizontal_accuracy: 5.0,
                };
                let got = CoreLocationExtractor { hyperplanes: &family }.extract(&sample, hlc(), 1);
                // Finite defaults narrow without saturating.
                let lat_q = if is_lat { n } else { (37.33f64 * 1_000_000.0) as i64 };
                let lon_q = (-122.03f64 * 1_000_000.0) as i64;
                let lat_bucket: i64 =
                    if is_lat { aux.parse().expect(&note) } else { (37.33f64 * 1_000_000.0).floor() as i64 };
                let lon_bucket = (-122.03f64 * 1_000_000.0).floor() as i64;
                let geohash = format!("{lat_bucket},{lon_bucket}");
                let words = [
                    (lat_q as u64).wrapping_mul(PRIME),
                    (lon_q as u64).wrapping_mul(PRIME),
                    (if is_lat { 10 } else { n }) as u64,
                    hash64(&geohash),
                ];
                assert_eq!(got.fingerprint, expected(words), "{note}");
            }
            "systemtelemetry.cpuPercent" | "systemtelemetry.batteryLevel" | "systemtelemetry.thermalState" => {
                let n: u64 = narrowed.parse().expect(&note);
                let (mut cpu, mut battery, mut thermal) = (12.5f32, 0.5f32, 1i32);
                match field {
                    "systemtelemetry.cpuPercent" => cpu = input.parse().expect(&note),
                    "systemtelemetry.batteryLevel" => battery = input.parse().expect(&note),
                    _ => thermal = input.parse().expect(&note),
                }
                let sample = SystemTelemetrySample {
                    cpu_percent: cpu,
                    memory_used_bytes: 7,
                    disk_free_bytes: 8,
                    network_up_bytes: 3,
                    network_down_bytes: 4,
                    battery_level: battery,
                    thermal_state: thermal,
                    capture_time: 1.0,
                };
                let got = SystemTelemetryExtractor { hyperplanes: &family }.extract(&sample, hlc(), 1);
                // Defaults: 12.5 * 100 = 1250, 0.5 * 1000 = 500, thermal 1.
                let cpu_word = if field == "systemtelemetry.cpuPercent" { n } else { 1250 };
                let battery_word = if field == "systemtelemetry.batteryLevel" { n } else { 500 };
                let thermal_word = if field == "systemtelemetry.thermalState" { n } else { 1 };
                let words = [
                    cpu_word.wrapping_mul(PRIME),
                    7,
                    7,
                    thermal_word.wrapping_mul(0x10000).wrapping_add(battery_word),
                ];
                assert_eq!(got.fingerprint, expected(words), "{note}");
            }
            "screentime.usageSeconds" => {
                let x: i64 = input.parse().expect(&note);
                let n: u64 = narrowed.parse().expect(&note);
                let sample = ScreenTimeSample {
                    app_bundle_id: "com.example".into(),
                    category_identifier: "social".into(),
                    usage_seconds: x,
                    pickups: 2,
                    notifications: 3,
                    window_start: 0.0,
                    window_end: 60.0,
                };
                let got = ScreenTimeExtractor { hyperplanes: &family }.extract(&sample, hlc(), 1);
                let words = [hash64("com.example"), hash64("social"), n, 2u64.wrapping_mul(0x100).wrapping_add(3)];
                assert_eq!(got.fingerprint, expected(words), "{note}");
            }
            other => panic!("unknown field {other}"),
        }
    }
    // Every field the table names ran.
    let want: BTreeMap<&str, usize> = [
        ("healthkit.endDate", 9),
        ("eventkit.startDate", 8),
        ("healthkit.value", 4),
        ("corelocation.latitude", 5),
        ("corelocation.altitude", 6),
        ("systemtelemetry.cpuPercent", 5),
        ("systemtelemetry.batteryLevel", 3),
        ("systemtelemetry.thermalState", 2),
        ("screentime.usageSeconds", 2),
    ]
    .into_iter()
    .collect();
    assert_eq!(seen, want);
}
