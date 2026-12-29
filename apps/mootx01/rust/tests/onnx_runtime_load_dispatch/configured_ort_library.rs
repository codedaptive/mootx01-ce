// codechi:test rit
//! The behaviour test: the configured `ort_library` reaches the span-encode step.

use super::backfill_run::run_backfill;
use super::staging::{create_estate, stage, Scratch};

/// The start of the span-encode line the backfill prints when the encoder is unavailable.
const SPAN_ENCODE_LINE: &str = "span encode: encoder unavailable";

/// The text the owner returns when no library path is configured and `ORT_DYLIB_PATH` is unset.
const NO_LIBRARY_PATH: &str = "no ONNX Runtime library: set ort_library or ORT_DYLIB_PATH";

/// The start of the text the owner returns when the configured library is missing. The path
/// follows it.
const LIBRARY_NOT_FOUND: &str = "ONNX Runtime library not found at ";

/// R-140, mootx01 gate: with `ORT_DYLIB_PATH` unset and only `recall_compression.ort_library`
/// set, `mootx01 upgrade --backfill-only` reaches the encoder build and hands the configured
/// library to the owner. The span-encode line then names that library as not found.
#[test]
fn r140_configured_ort_library_reaches_span_encode_backfill() {
    let scratch = Scratch::new();
    stage(&scratch);
    let estate = create_estate(&scratch);
    let run = run_backfill(&scratch, &estate);

    let Some(line) = run.stdout.lines().find(|line| line.contains(SPAN_ENCODE_LINE)) else {
        panic!(
            "the span-encode step did not reach the encoder build, so the owner was never asked; \
             check the staging:\n{}",
            run.describe()
        );
    };
    let expected = format!("{LIBRARY_NOT_FOUND}{}", scratch.library().display());
    assert!(
        line.contains(&expected),
        "the span-encode line does not name the configured library as missing. Expected `{expected}` \
         on that line: the ort_library setting did not reach the ONNX Runtime owner.\n{}",
        run.describe()
    );
    let combined = format!("{}{}", run.stdout, run.stderr);
    assert!(
        !combined.contains(NO_LIBRARY_PATH),
        "the run reports that no library path was configured (`{NO_LIBRARY_PATH}`), so \
         ort_library was not read.\n{}",
        run.describe()
    );
}
