// codechi:test zit
// The golden-pin parity test: reads the shared fixture
// Tests/Conformance/packager_golden_pins.json and asserts every pin.
// Past 150 lines: one 86-line test plus the fixture types and tag decoders only it uses.

use std::path::PathBuf;

use genius_locus_kit::packager::{
    GLKResultsPackager, PackagerAnswerMode, PackagerConfidenceLevel, PackagerThresholds,
};
use genius_locus_kit::recall::RecallHit;

use super::support::{make_hit, make_result, HitFixture};

// ---------------------------------------------------------------------------
// Fixture parsing
// ---------------------------------------------------------------------------

#[derive(serde::Deserialize)]
struct Fixture {
    pins: Vec<Pin>,
    thresholds: ThresholdFixture,
}

#[derive(serde::Deserialize)]
struct ThresholdFixture {
    t1: f64,
    t2: f64,
    t1_prime: f64,
    t3_prime: f64,
    c: f64,
    k_min: usize,
    k_max: usize,
}

#[derive(serde::Deserialize)]
struct Pin {
    id: String,
    mode: String,
    composed_answer: Option<String>,
    hits: Vec<HitFixture>,
    expected: ExpectedFixture,
}

#[derive(serde::Deserialize)]
struct ExpectedFixture {
    level: String,
    confidence: Option<String>,
    has_answer_block: bool,
    row_count: usize,
    total_count: usize,
}

/// Map mode string from fixture JSON to PackagerAnswerMode.
fn parse_mode(s: &str) -> PackagerAnswerMode {
    match s {
        "never" => PackagerAnswerMode::Never,
        "always" => PackagerAnswerMode::Always,
        "auto" => PackagerAnswerMode::Auto,
        other => panic!("unknown mode in fixture: {other}"),
    }
}

/// Map expected level string to a comparable tag for assertions.
fn level_tag(packaged: &genius_locus_kit::packager::GLKPackagedResult) -> &'static str {
    match packaged.level {
        genius_locus_kit::packager::GLKResponseLevel::L0AnswerOnly => "l0AnswerOnly",
        genius_locus_kit::packager::GLKResponseLevel::L1Full => "l1Full",
        genius_locus_kit::packager::GLKResponseLevel::RowsOnly => "rowsOnly",
    }
}

/// Map confidence to a string for assertion.
fn confidence_tag(c: PackagerConfidenceLevel) -> &'static str {
    match c {
        PackagerConfidenceLevel::Confident => "confident",
        PackagerConfidenceLevel::Intermediate => "intermediate",
        PackagerConfidenceLevel::Weak => "weak",
    }
}

// ---------------------------------------------------------------------------
// Parity test — reads the shared fixture and asserts all pins
// ---------------------------------------------------------------------------

#[test]
fn packager_golden_pins_match_swift_twin() {
    // Resolve the shared fixture path relative to this crate's Cargo.toml.
    // CARGO_MANIFEST_DIR is the absolute path to the crate root (the rust/ dir).
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let fixture_path = manifest_dir.join("../Tests/Conformance/packager_golden_pins.json");

    let raw = std::fs::read_to_string(&fixture_path).unwrap_or_else(|e| {
        panic!(
            "Could not read packager fixture at {}: {e}",
            fixture_path.display()
        )
    });

    let fixture: Fixture = serde_json::from_str(&raw)
        .unwrap_or_else(|e| panic!("Could not parse packager fixture: {e}"));

    let thresholds = PackagerThresholds {
        t1: fixture.thresholds.t1,
        t2: fixture.thresholds.t2,
        t1_prime: fixture.thresholds.t1_prime,
        t3_prime: fixture.thresholds.t3_prime,
        c: fixture.thresholds.c,
        k_min: fixture.thresholds.k_min,
        k_max: fixture.thresholds.k_max,
    };

    let packager = GLKResultsPackager::new();

    for pin in &fixture.pins {
        let hits: Vec<RecallHit> = pin.hits.iter().map(make_hit).collect();
        let result = make_result(hits);
        let mode = parse_mode(&pin.mode);
        let composed = pin.composed_answer.as_deref();

        let packaged = packager.package(&result, mode, composed, thresholds);

        // Assert level matches fixture.
        let actual_level = level_tag(&packaged);
        assert_eq!(
            actual_level, pin.expected.level,
            "[{}] level mismatch: expected '{}', got '{}'",
            pin.id, pin.expected.level, actual_level
        );

        // Assert has_answer_block matches fixture.
        let has_block = packaged.answer_block.is_some();
        assert_eq!(
            has_block, pin.expected.has_answer_block,
            "[{}] has_answer_block mismatch: expected {}, got {}",
            pin.id, pin.expected.has_answer_block, has_block
        );

        // Assert confidence matches fixture when expected.
        if let Some(ref expected_conf) = pin.expected.confidence {
            let block = packaged.answer_block.as_ref().unwrap_or_else(|| {
                panic!("[{}] expected answer block with confidence '{}', got None", pin.id, expected_conf)
            });
            let actual_conf = confidence_tag(block.confidence_level);
            assert_eq!(
                actual_conf, expected_conf.as_str(),
                "[{}] confidence mismatch: expected '{}', got '{}'",
                pin.id, expected_conf, actual_conf
            );
        } else {
            assert!(
                packaged.answer_block.is_none(),
                "[{}] expected no answer block but got Some (spec §5: WEAK must not carry answer)",
                pin.id
            );
        }

        // Assert row_count matches fixture.
        assert_eq!(
            packaged.rows.len(), pin.expected.row_count,
            "[{}] row_count mismatch: expected {}, got {}",
            pin.id, pin.expected.row_count, packaged.rows.len()
        );

        // Assert total_count matches fixture.
        assert_eq!(
            packaged.total_count, pin.expected.total_count,
            "[{}] total_count mismatch: expected {}, got {}",
            pin.id, pin.expected.total_count, packaged.total_count
        );
    }
}
