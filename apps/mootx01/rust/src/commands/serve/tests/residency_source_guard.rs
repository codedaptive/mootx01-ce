// codechi:test rit
//! commands/serve/tests/residency_source_guard.rs — startup once: the source-text guard over serve's
//! whole production code (serve.rs and the files in serve/), so a residency parse or a shared-ledger
//! apply moved into a serve/ file is still counted.

use super::support::serve_production_text;

/// serve's production code, comments removed: `serve_production_text()` with whole-line comments
/// (`//`, `///`, `//!`) and trailing ` //` comments dropped so a comment that names
/// `ServeResidency::parse(` or the shared ledger cannot be counted as a call.
/// The trailing-comment cut needs the space before `//`, which keeps a URL
/// such as `http://127.0.0.1` inside a string literal intact.
fn serve_production_code() -> String {
    serve_production_text()
        .lines()
        .map(|line| {
            if line.trim_start().starts_with("//") {
                ""
            } else {
                match line.find(" //") {
                    Some(at) => &line[..at],
                    None => line,
                }
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// `text` with all whitespace removed, so a match survives rustfmt moving an
/// argument list onto its own lines.
fn without_whitespace(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

/// `serve` parses the operator's value once. Two parses would let the
/// warning, the hint, and the ledger cap come from different reads of the
/// environment.
#[test]
fn serve_parses_the_residency_value_exactly_once() {
    let code = serve_production_code();
    assert_eq!(
        code.matches("ServeResidency::parse(").count(),
        1,
        "serve's production code must call ServeResidency::parse( exactly once"
    );
}

/// `serve` configures the process-wide ledger once, with the parsed posture.
/// The one reference to the shared ledger is the argument of that apply.
#[test]
fn serve_applies_the_residency_to_the_shared_ledger_exactly_once() {
    let code = without_whitespace(&serve_production_code());
    assert_eq!(
        code.matches("ResidentMemoryLedger::shared()").count(),
        1,
        "serve's production code must reference ResidentMemoryLedger::shared() exactly once"
    );
    assert_eq!(
        code.matches(".apply(ResidentMemoryLedger::shared(),").count(),
        1,
        "that one reference must be the ledger argument of ServeResidency::apply"
    );
}

/// `serve` resolves the budget against this machine's physical memory. A fraction
/// budget is a share of that figure; `None` is the undetectable case, which leaves
/// a fraction budget with no cap, so the argument must be the detected figure.
#[test]
fn serve_applies_with_this_machines_physical_memory() {
    let code = without_whitespace(&serve_production_code());
    let call = ".apply(ResidentMemoryLedger::shared(),persistence_kit::physical_memory_bytes())";
    assert_eq!(
        code.matches(call).count(),
        1,
        "the shared-ledger apply must pass persistence_kit::physical_memory_bytes()"
    );
}

/// The value comes from the `MOOTX01_RESIDENCY` environment variable, read
/// at one site.
#[test]
fn serve_reads_the_residency_environment_variable() {
    let code = serve_production_code();
    assert_eq!(
        code.matches("\"MOOTX01_RESIDENCY\"").count(),
        1,
        "serve's production code must name the \"MOOTX01_RESIDENCY\" variable exactly once"
    );
}

/// The ledger is configured before the estate is chosen, so the cap is in force
/// before any store opened by that estate can charge it.
#[test]
fn serve_configures_the_ledger_before_choosing_the_estate_backend() {
    let code = without_whitespace(&serve_production_code());
    let parse_at = code
        .find("ServeResidency::parse(")
        .expect("serve's production code must call ServeResidency::parse(");
    let apply_at = code
        .find(".apply(ResidentMemoryLedger::shared(),")
        .expect("serve's production code must apply the parsed residency to ResidentMemoryLedger::shared()");
    let estate_at = code
        .find("letruntime_estate")
        .expect("serve's production code must still choose the runtime estate in `let runtime_estate`");
    assert!(
        parse_at < apply_at,
        "the residency is parsed ({parse_at}) before it is applied ({apply_at})"
    );
    assert!(
        apply_at < estate_at,
        "the residency is applied ({apply_at}) before the runtime estate is chosen ({estate_at})"
    );
}
